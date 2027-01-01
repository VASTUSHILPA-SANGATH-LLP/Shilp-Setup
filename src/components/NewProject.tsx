import { FormEvent, useEffect, useMemo, useRef, useState } from "react";
import { AlertTriangle, Minus, Plus } from "lucide-react";
import {
  buildPreview,
  CommandError,
  createProject,
  CreateProjectInput,
  CreateProjectResult,
  isCommandError,
  PreviewTree,
} from "../lib/api";
import { FolderTreeNode } from "./FolderTree";
import {
  capitalizeLiveWords,
  formatProjectFolderName,
  formatSubProjectFolderName,
  sanitizeSpaces,
  validateAbv,
  validateId,
  validateProjectName,
  validateSubProjectName,
} from "../lib/validation";

interface SubRow {
  key: number;
  subId: string;
  name: string;
}

interface NewProjectProps {
  existingProjectFolders: string[];
  syncTick?: number;
  onCreated: (result: CreateProjectResult) => void;
  onCancel: () => void;
}

export function NewProject({
  existingProjectFolders,
  syncTick = 0,
  onCreated,
  onCancel,
}: NewProjectProps) {
  const nextRowKey = useRef(1);
  const [name, setName] = useState("");
  const [projectId, setProjectId] = useState("");
  const [abv, setAbv] = useState("");
  const [subProjects, setSubProjects] = useState<SubRow[]>([]);

  const [touched, setTouched] = useState<Record<string, boolean>>({});
  const [submitAttempted, setSubmitAttempted] = useState(false);
  const [serverFieldErrors, setServerFieldErrors] = useState<
    Record<string, string>
  >({});
  const [bannerError, setBannerError] = useState<CommandError | null>(null);
  const [creating, setCreating] = useState(false);

  const [preview, setPreview] = useState<PreviewTree | null>(null);
  const [treeOverrides, setTreeOverrides] = useState<Record<string, boolean>>(
    {},
  );

  const payload: CreateProjectInput = useMemo(
    () => ({
      name,
      projectId,
      abv,
      subProjects: subProjects.map((row) => ({
        subId: row.subId,
        name: row.name,
      })),
    }),
    [name, projectId, abv, subProjects],
  );

  useEffect(() => {
    let active = true;
    const timer = window.setTimeout(() => {
      void buildPreview(payload)
        .then((tree) => {
          if (active) setPreview(tree);
        })
        .catch(() => {
          // Preview errors are non-fatal; validation handles field feedback.
        });
    }, 35);
    return () => {
      active = false;
      window.clearTimeout(timer);
    };
  }, [payload, syncTick]);

  const clientErrors = useMemo(() => {
    const errs: Record<string, string> = {};

    const nameErr = validateProjectName(name);
    if (nameErr) errs.name = nameErr;

    const pidErr = validateId(projectId, "Enter a project ID.");
    if (pidErr) errs.projectId = pidErr;

    const abvErr = validateAbv(abv);
    if (abvErr) errs.abv = abvErr;

    if (!pidErr && !abvErr) {
      const candidate = formatProjectFolderName(projectId, abv).toLowerCase();
      if (
        existingProjectFolders.some(
          (f) => f.normalize("NFC").toLowerCase() === candidate,
        )
      ) {
        errs.projectId = "That project folder already exists.";
      }
    }

    const seenIds = new Map<string, number>();
    const seenFolders = new Map<string, number>();

    subProjects.forEach((row, idx) => {
      const idErr = validateId(row.subId, "Enter a sub-project ID.");
      if (idErr) {
        errs[`subProjects.${idx}.subId`] = idErr;
      } else {
        const idLower = sanitizeSpaces(row.subId).value.toLowerCase();
        const firstIdx = seenIds.get(idLower);
        if (firstIdx !== undefined) {
          errs[`subProjects.${firstIdx}.subId`] =
            "That ID is already used in this project.";
          errs[`subProjects.${idx}.subId`] =
            "That ID is already used in this project.";
        } else {
          seenIds.set(idLower, idx);
        }
      }

      const subNameErr = validateSubProjectName(row.name);
      if (subNameErr) {
        errs[`subProjects.${idx}.name`] = subNameErr;
      } else if (!idErr) {
        const folderLower = formatSubProjectFolderName(
          row.subId,
          row.name,
        ).toLowerCase();
        const firstFolderIdx = seenFolders.get(folderLower);
        if (firstFolderIdx !== undefined) {
          errs[`subProjects.${firstFolderIdx}.name`] =
            "That sub-project folder is already used in this project.";
          errs[`subProjects.${idx}.name`] =
            "That sub-project folder is already used in this project.";
        } else {
          seenFolders.set(folderLower, idx);
        }
      }
    });

    return errs;
  }, [name, projectId, abv, subProjects, existingProjectFolders]);

  function getError(fieldKey: string, touchedKey = fieldKey): string | null {
    if (serverFieldErrors[fieldKey]) {
      return serverFieldErrors[fieldKey];
    }
    if (submitAttempted || touched[touchedKey]) {
      return clientErrors[fieldKey] ?? null;
    }
    return null;
  }

  function markTouched(fieldKey: string) {
    setTouched((prev) => ({ ...prev, [fieldKey]: true }));
  }

  function clearServerError(fieldKey: string) {
    setServerFieldErrors((prev) => {
      if (!(fieldKey in prev)) return prev;
      const next = { ...prev };
      delete next[fieldKey];
      return next;
    });
  }

  function handleAddRow() {
    const key = nextRowKey.current;
    nextRowKey.current += 1;
    setSubProjects((prev) => [...prev, { key, subId: "", name: "" }]);
  }

  function handleRemoveRow(key: number) {
    setSubProjects((prev) => prev.filter((row) => row.key !== key));
    setServerFieldErrors({});
  }

  function handleToggleNode(path: string, currentlyExpanded: boolean) {
    setTreeOverrides((prev) => ({ ...prev, [path]: !currentlyExpanded }));
  }

  async function handleSubmit(e: FormEvent) {
    e.preventDefault();
    setSubmitAttempted(true);
    setBannerError(null);
    setServerFieldErrors({});

    if (Object.keys(clientErrors).length > 0) {
      return;
    }

    if (creating) return;
    setCreating(true);
    try {
      const result = await createProject(payload);
      onCreated(result);
    } catch (err) {
      if (isCommandError(err)) {
        if (err.fieldErrors.length > 0) {
          const mapped: Record<string, string> = {};
          for (const fe of err.fieldErrors) {
            mapped[fe.field] = fe.message;
          }
          setServerFieldErrors(mapped);
        }
        if (err.fieldErrors.length === 0 || err.path) {
          setBannerError(err);
        }
      } else {
        setBannerError({
          message:
            "Couldn't create the folders. Check that the location is writable and try again.",
          path: null,
          fieldErrors: [],
        });
      }
    } finally {
      setCreating(false);
    }
  }

  const nameError = getError("name");
  const projectIdError = getError("projectId");
  const abvError = getError("abv");

  return (
    <div className="new-project-layout">
      <div className="new-project-form-col">
        <form className="new-project-form" onSubmit={handleSubmit} noValidate>
          <div className="new-project-scroll">
            <div className="new-project-inner">
              <h1 className="screen-title">New project</h1>

              {bannerError && (
                <div className="error-banner" role="alert">
                  <AlertTriangle size={15} className="error-banner-icon" />
                  <div className="error-banner-content">
                    <div>{bannerError.message}</div>
                    {bannerError.path && (
                      <div className="error-banner-path">{bannerError.path}</div>
                    )}
                  </div>
                </div>
              )}

              <div className="field-group">
                <label className="field-label" htmlFor="project-name-input">
                  Project name
                </label>
                <input
                  id="project-name-input"
                  type="text"
                  autoFocus
                  autoComplete="off"
                  autoCorrect="off"
                  autoCapitalize="off"
                  spellCheck={false}
                  className={`text-input${nameError ? " has-error" : ""}`}
                  value={name}
                  placeholder="e.g. Marina Heights"
                  onChange={(e) => {
                    const el = e.currentTarget;
                    const pos = el.selectionStart;
                    const next = capitalizeLiveWords(el.value);
                    setName(next);
                    clearServerError("name");
                    if (pos !== null && next.length === el.value.length) {
                      requestAnimationFrame(() => {
                        if (document.activeElement === el) {
                          el.setSelectionRange(pos, pos);
                        }
                      });
                    }
                  }}
                  onBlur={() => markTouched("name")}
                />
                {nameError && <span className="field-error">{nameError}</span>}
              </div>

              <div className="field-row-2">
                <div className="field-group">
                  <label className="field-label" htmlFor="project-id-input">
                    Project ID
                  </label>
                  <input
                    id="project-id-input"
                    type="text"
                    autoComplete="off"
                    autoCorrect="off"
                    autoCapitalize="off"
                    spellCheck={false}
                    className={`text-input${projectIdError ? " has-error" : ""}`}
                    value={projectId}
                    placeholder="e.g. 2041"
                    onChange={(e) => {
                      setProjectId(e.target.value);
                      clearServerError("projectId");
                    }}
                    onBlur={() => markTouched("projectId")}
                  />
                  {projectIdError && (
                    <span className="field-error">{projectIdError}</span>
                  )}
                </div>

                <div className="field-group">
                  <label className="field-label" htmlFor="project-abv-input">
                    Abbreviation
                  </label>
                  <input
                    id="project-abv-input"
                    type="text"
                    autoComplete="off"
                    autoCorrect="off"
                    autoCapitalize="off"
                    spellCheck={false}
                    className={`text-input${abvError ? " has-error" : ""}`}
                    value={abv}
                    placeholder="e.g. MRH"
                    onChange={(e) => {
                      const el = e.currentTarget;
                      const pos = el.selectionStart;
                      const next = el.value.toUpperCase();
                      setAbv(next);
                      clearServerError("abv");
                      clearServerError("projectId");
                      if (pos !== null && next.length === el.value.length) {
                        requestAnimationFrame(() => {
                          if (document.activeElement === el) {
                            el.setSelectionRange(pos, pos);
                          }
                        });
                      }
                    }}
                    onBlur={() => markTouched("abv")}
                  />
                  {abvError && <span className="field-error">{abvError}</span>}
                </div>
              </div>

              <div className="field-group field-group-tight">
                <span className="field-label">Sub-projects</span>

                {subProjects.length === 0 ? (
                  <p className="field-hint">
                    No sub-projects added. Template folders will be created directly inside the project folder.
                  </p>
                ) : (
                  <>
                    <div className="subproject-col-headers">
                      <span className="subproject-col-heading">ID</span>
                      <span className="subproject-col-heading">Name</span>
                      <span aria-hidden="true" />
                    </div>

                    <div className="subproject-rows">
                      {subProjects.map((row, idx) => {
                        const idFieldKey = `subProjects.${idx}.subId`;
                        const nameFieldKey = `subProjects.${idx}.name`;
                        const idTouchedKey = `row-${row.key}-subId`;
                        const nameTouchedKey = `row-${row.key}-name`;
                        const rowIdErr = getError(idFieldKey, idTouchedKey);
                        const rowNameErr = getError(nameFieldKey, nameTouchedKey);

                        return (
                          <div key={row.key} className="subproject-row-wrap">
                            <div className="subproject-row">
                              <input
                                aria-label={`Sub-project ${idx + 1} ID`}
                                type="text"
                                autoComplete="off"
                                autoCorrect="off"
                                autoCapitalize="off"
                                spellCheck={false}
                                className={`text-input${rowIdErr ? " has-error" : ""}`}
                                value={row.subId}
                                placeholder="e.g. 101"
                                onChange={(e) => {
                                  const nextId = e.target.value;
                                  setSubProjects((prev) =>
                                    prev.map((item) =>
                                      item.key === row.key
                                        ? { ...item, subId: nextId }
                                        : item,
                                    ),
                                  );
                                  clearServerError(idFieldKey);
                                }}
                                onBlur={() => markTouched(idTouchedKey)}
                              />

                              <input
                                aria-label={`Sub-project ${idx + 1} name`}
                                type="text"
                                autoComplete="off"
                                autoCorrect="off"
                                autoCapitalize="off"
                                spellCheck={false}
                                className={`text-input${rowNameErr ? " has-error" : ""}`}
                                value={row.name}
                                placeholder="e.g. Tower A"
                                onChange={(e) => {
                                  const el = e.currentTarget;
                                  const pos = el.selectionStart;
                                  const nextName = capitalizeLiveWords(el.value);
                                  setSubProjects((prev) =>
                                    prev.map((item) =>
                                      item.key === row.key
                                        ? { ...item, name: nextName }
                                        : item,
                                    ),
                                  );
                                  clearServerError(nameFieldKey);
                                  if (pos !== null && nextName.length === el.value.length) {
                                    requestAnimationFrame(() => {
                                      if (document.activeElement === el) {
                                        el.setSelectionRange(pos, pos);
                                      }
                                    });
                                  }
                                }}
                                onBlur={() => markTouched(nameTouchedKey)}
                              />

                              <button
                                type="button"
                                className="icon-btn-round"
                                aria-label="Remove sub-project"
                                onClick={() => handleRemoveRow(row.key)}
                              >
                                <Minus size={14} />
                              </button>
                            </div>

                            {(rowIdErr || rowNameErr) && (
                              <div className="subproject-row-errors">
                                {rowIdErr && (
                                  <span className="field-error">{rowIdErr}</span>
                                )}
                                {rowNameErr && (
                                  <span className="field-error">{rowNameErr}</span>
                                )}
                              </div>
                            )}
                          </div>
                        );
                      })}
                    </div>
                  </>
                )}

                <button
                  type="button"
                  className="btn-text btn-dashed-add"
                  onClick={handleAddRow}
                >
                  <Plus size={14} />
                  Add sub-project
                </button>
              </div>
            </div>
          </div>

          <div className="new-project-footer">
            <div className="new-project-footer-inner">
              <button
                type="submit"
                className="btn btn-primary btn-main"
                disabled={creating}
              >
                {creating ? "Creating..." : "Create project"}
              </button>
              <button
                type="button"
                className="btn btn-danger-tint btn-main"
                disabled={creating}
                onClick={onCancel}
              >
                Cancel
              </button>
            </div>
          </div>
        </form>
      </div>

      <aside className="preview-column">
        <div className="preview-header">
          <span className="preview-header-title">Live preview</span>
          <span className="preview-count">
            {preview ? `${preview.totalFolders} folders` : ""}
          </span>
        </div>
        <div className="preview-tree-scroll">
          {preview && (
            <FolderTreeNode
              node={preview.root}
              depth={0}
              nodePath="root"
              overrides={treeOverrides}
              onToggle={handleToggleNode}
            />
          )}
        </div>
      </aside>
    </div>
  );
}
