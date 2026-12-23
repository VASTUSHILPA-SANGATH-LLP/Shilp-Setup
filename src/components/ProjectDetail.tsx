import { FormEvent, useEffect, useMemo, useRef, useState } from "react";
import {
  AlertTriangle,
  Check,
  Folder,
  FolderTree,
  MoreHorizontal,
  Pencil,
  Plus,
  Trash2,
  X,
} from "lucide-react";
import {
  addSubproject,
  CommandError,
  createMissingFolders,
  deleteProject,
  deleteSubproject,
  fileManagerLabel,
  getProjectTree,
  isCommandError,
  PreviewTree,
  ProjectRecord,
  ProjectStatus,
  projectStatus,
  recreateProjectFolders,
  recreateSubprojectFolders,
  renameProject,
  renameSubproject,
  revealInFinder,
} from "../lib/api";
import { FolderTreeNode } from "./FolderTree";
import {
  capitalizeLiveWords,
  formatSubProjectFolderName,
  sanitizeSpaces,
  validateAbv,
  validateId,
  validateProjectName,
  validateSubProjectName,
} from "../lib/validation";

interface ProjectDetailProps {
  project: ProjectRecord;
  projectsRoot: string | null;
  syncTick: number;
  onUpdated: () => Promise<void>;
  onRemoved: () => Promise<void>;
}

function formatCreatedDate(iso: string): string {
  const parsed = new Date(iso);
  if (Number.isNaN(parsed.getTime())) {
    return iso;
  }
  return parsed.toLocaleDateString(undefined, {
    year: "numeric",
    month: "short",
    day: "numeric",
  });
}

export function ProjectDetail({
  project,
  projectsRoot,
  syncTick,
  onUpdated,
  onRemoved,
}: ProjectDetailProps) {
  const [status, setStatus] = useState<ProjectStatus | null>(null);
  const [bannerError, setBannerError] = useState<CommandError | null>(null);
  const [inlineSuccess, setInlineSuccess] = useState<string | null>(null);

  const [menuOpen, setMenuOpen] = useState(false);
  const menuRef = useRef<HTMLDivElement>(null);

  const [renamingOpen, setRenamingOpen] = useState(false);
  const [renameValue, setRenameValue] = useState("");
  const [renameTouched, setRenameTouched] = useState(false);
  const [renameServerError, setRenameServerError] = useState<string | null>(null);
  const [renamingBusy, setRenamingBusy] = useState(false);

  const [editingIdOpen, setEditingIdOpen] = useState(false);
  const [projectIdValue, setProjectIdValue] = useState("");
  const [idTouched, setIdTouched] = useState(false);
  const [idServerError, setIdServerError] = useState<string | null>(null);
  const [idBusy, setIdBusy] = useState(false);

  const [editingAbvOpen, setEditingAbvOpen] = useState(false);
  const [abvValue, setAbvValue] = useState("");
  const [abvTouched, setAbvTouched] = useState(false);
  const [abvServerError, setAbvServerError] = useState<string | null>(null);
  const [abvBusy, setAbvBusy] = useState(false);

  const [repairBusy, setRepairBusy] = useState(false);

  const [addingOpen, setAddingOpen] = useState(false);
  const [subId, setSubId] = useState("");
  const [subName, setSubName] = useState("");
  const [touched, setTouched] = useState<{ subId?: boolean; name?: boolean }>(
    {},
  );
  const [submitAttempted, setSubmitAttempted] = useState(false);
  const [serverErrors, setServerErrors] = useState<Record<string, string>>({});
  const [addingBusy, setAddingBusy] = useState(false);

  const [editingSubFolder, setEditingSubFolder] = useState<string | null>(null);
  const [subRenameIdValue, setSubRenameIdValue] = useState("");
  const [subRenameValue, setSubRenameValue] = useState("");
  const [subRenameTouched, setSubRenameTouched] = useState(false);
  const [subRenameServerError, setSubRenameServerError] = useState<string | null>(null);
  const [subRenamingBusy, setSubRenamingBusy] = useState(false);

  const [confirmDeleteDiskOpen, setConfirmDeleteDiskOpen] = useState(false);
  const [confirmDeleteSub, setConfirmDeleteSub] = useState<{
    folderName: string;
    name: string;
  } | null>(null);
  const [removing, setRemoving] = useState(false);

  const [treeOpen, setTreeOpen] = useState(false);
  const [diskTree, setDiskTree] = useState<PreviewTree | null>(null);
  const [treeLoading, setTreeLoading] = useState(false);
  const [treeError, setTreeError] = useState<string | null>(null);
  const [treeOverrides, setTreeOverrides] = useState<Record<string, boolean>>(
    {},
  );

  async function refreshStatus(uuid: string) {
    try {
      const next = await projectStatus(uuid);
      setStatus(next);
    } catch (err) {
      setBannerError(
        isCommandError(err)
          ? err
          : {
              message: "Couldn't inspect project folders on disk.",
              path: null,
              fieldErrors: [],
            },
      );
    }
  }

  useEffect(() => {
    setBannerError(null);
    setInlineSuccess(null);
    setMenuOpen(false);
    setRenamingOpen(false);
    setRenameValue("");
    setRenameTouched(false);
    setRenameServerError(null);
    setEditingIdOpen(false);
    setProjectIdValue("");
    setIdTouched(false);
    setIdServerError(null);
    setEditingAbvOpen(false);
    setAbvValue("");
    setAbvTouched(false);
    setAbvServerError(null);
    setAddingOpen(false);
    setSubId("");
    setSubName("");
    setTouched({});
    setSubmitAttempted(false);
    setServerErrors({});
    setEditingSubFolder(null);
    setSubRenameIdValue("");
    setSubRenameValue("");
    setSubRenameTouched(false);
    setSubRenameServerError(null);
    setConfirmDeleteDiskOpen(false);
    setConfirmDeleteSub(null);
    setStatus(null);
    setDiskTree(null);
    setTreeLoading(false);
    setTreeError(null);
    setTreeOverrides({});
  }, [project.uuid]);

  useEffect(() => {
    if (!inlineSuccess) return;
    const timer = window.setTimeout(() => setInlineSuccess(null), 4000);
    return () => window.clearTimeout(timer);
  }, [inlineSuccess]);

  useEffect(() => {
    if (!menuOpen) return;
    function handlePointerDown(e: MouseEvent) {
      if (menuRef.current && !menuRef.current.contains(e.target as Node)) {
        setMenuOpen(false);
      }
    }
    function handleKeyDown(e: KeyboardEvent) {
      if (e.key === "Escape") {
        setMenuOpen(false);
      }
    }
    window.addEventListener("mousedown", handlePointerDown);
    window.addEventListener("keydown", handleKeyDown);
    return () => {
      window.removeEventListener("mousedown", handlePointerDown);
      window.removeEventListener("keydown", handleKeyDown);
    };
  }, [menuOpen]);

  useEffect(() => {
    void refreshStatus(project.uuid);
  }, [project.uuid, syncTick]);

  useEffect(() => {
    if (!treeOpen) return;
    let active = true;
    setTreeLoading(true);
    setTreeError(null);
    void getProjectTree(project.uuid)
      .then((tree) => {
        if (active) setDiskTree(tree);
      })
      .catch((err) => {
        if (active) {
          setDiskTree(null);
          setTreeError(
            isCommandError(err)
              ? err.message
              : "Couldn't load folder tree.",
          );
        }
      })
      .finally(() => {
        if (active) setTreeLoading(false);
      });
    return () => {
      active = false;
    };
  }, [project.uuid, syncTick, treeOpen]);

  function handleToggleTreeNode(path: string, currentlyExpanded: boolean) {
    setTreeOverrides((prev) => ({ ...prev, [path]: !currentlyExpanded }));
  }

  useEffect(() => {
    if (!confirmDeleteDiskOpen && !confirmDeleteSub) return;
    function onKeyDown(e: KeyboardEvent) {
      if (e.key === "Escape") {
        setConfirmDeleteDiskOpen(false);
        setConfirmDeleteSub(null);
      }
    }
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [confirmDeleteDiskOpen, confirmDeleteSub]);

  const clientErrors = useMemo(() => {
    const errs: Record<string, string> = {};
    const idErr = validateId(subId, "Enter a sub-project ID.");
    if (idErr) {
      errs.subId = idErr;
    } else {
      const idLower = sanitizeSpaces(subId).value.toLowerCase();
      if (
        project.subProjects.some(
          (sp) => sp.subId.normalize("NFC").toLowerCase() === idLower,
        )
      ) {
        errs.subId = "That ID is already used in this project.";
      }
    }

    const nameErr = validateSubProjectName(subName);
    if (nameErr) {
      errs.name = nameErr;
    } else if (!idErr) {
      const folderLower = formatSubProjectFolderName(subId, subName).toLowerCase();
      if (
        project.subProjects.some(
          (sp) => sp.folderName.normalize("NFC").toLowerCase() === folderLower,
        )
      ) {
        errs.name = "That sub-project folder is already used in this project.";
      }
    }
    return errs;
  }, [subId, subName, project.subProjects]);

  const subIdError =
    serverErrors.subId ??
    (submitAttempted || touched.subId ? clientErrors.subId ?? null : null);
  const subNameError =
    serverErrors.name ??
    (submitAttempted || touched.name ? clientErrors.name ?? null : null);

  async function handleOpenFinder() {
    setBannerError(null);
    const sep = projectsRoot && projectsRoot.includes("\\") ? "\\" : "/";
    const targetPath =
      status?.projectPath ??
      (projectsRoot ? `${projectsRoot.replace(/[/\\]+$/, "")}${sep}${project.folderName}` : "");
    if (!targetPath) return;

    try {
      await revealInFinder(targetPath);
    } catch (err) {
      setBannerError(
        isCommandError(err)
          ? err
          : {
              message: "Couldn't open folder.",
              path: targetPath,
              fieldErrors: [],
            },
      );
    }
  }

  function clearServerError(field: "subId" | "name") {
    setServerErrors((prev) => {
      if (!(field in prev)) return prev;
      const next = { ...prev };
      delete next[field];
      return next;
    });
  }

  function resetInlineForm() {
    setAddingOpen(false);
    setSubId("");
    setSubName("");
    setTouched({});
    setSubmitAttempted(false);
    setServerErrors({});
    setBannerError(null);
  }

  async function handleAddSubmit(e: FormEvent) {
    e.preventDefault();
    setSubmitAttempted(true);
    setBannerError(null);
    setServerErrors({});

    if (Object.keys(clientErrors).length > 0) {
      return;
    }
    if (addingBusy) return;

    setAddingBusy(true);
    try {
      const result = await addSubproject(project.uuid, subId, subName);
      resetInlineForm();
      await onUpdated();
      await refreshStatus(project.uuid);
      setInlineSuccess(
        `Sub-project added. ${result.counts.verified} folders created.`,
      );
    } catch (err) {
      if (isCommandError(err)) {
        if (err.fieldErrors.length > 0) {
          const mapped: Record<string, string> = {};
          for (const fe of err.fieldErrors) {
            mapped[fe.field] = fe.message;
          }
          setServerErrors(mapped);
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
      setAddingBusy(false);
    }
  }

  const renameError =
    renameServerError ??
    (renameTouched ? validateProjectName(renameValue) : null);

  function openRename() {
    setBannerError(null);
    setRenameServerError(null);
    setRenameTouched(false);
    setRenameValue(capitalizeLiveWords(project.name));
    setRenamingOpen(true);
  }

  async function handleRenameSubmit(e: FormEvent) {
    e.preventDefault();
    setRenameTouched(true);
    setRenameServerError(null);
    const nameErr = validateProjectName(renameValue);
    if (nameErr) return;
    if (renamingBusy) return;

    setRenamingBusy(true);
    try {
      await renameProject(project.uuid, renameValue);
      setRenamingOpen(false);
      await onUpdated();
    } catch (err) {
      if (isCommandError(err)) {
        const msg = err.fieldErrors[0]?.message ?? err.message;
        setRenameServerError(msg);
      } else {
        setRenameServerError("Couldn't rename project.");
      }
    } finally {
      setRenamingBusy(false);
    }
  }

  async function handleProjectIdSubmit(e: FormEvent) {
    e.preventDefault();
    setIdTouched(true);
    setIdServerError(null);
    const err = validateId(projectIdValue, "Enter a project ID.");
    if (err || idBusy) return;

    setIdBusy(true);
    try {
      const updated = await renameProject(project.uuid, project.name, projectIdValue);
      setEditingIdOpen(false);
      await onUpdated();
      setInlineSuccess(`Project ID updated to ${updated.projectId} (${updated.folderName}).`);
    } catch (err) {
      if (isCommandError(err)) {
        setIdServerError(err.fieldErrors[0]?.message ?? err.message);
      } else {
        setIdServerError("Couldn't update project ID.");
      }
    } finally {
      setIdBusy(false);
    }
  }

  async function handleAbvSubmit(e: FormEvent) {
    e.preventDefault();
    setAbvTouched(true);
    setAbvServerError(null);
    const err = validateAbv(abvValue);
    if (err || abvBusy) return;

    setAbvBusy(true);
    try {
      const updated = await renameProject(project.uuid, project.name, undefined, abvValue);
      setEditingAbvOpen(false);
      await onUpdated();
      setInlineSuccess(`Abbreviation updated to ${updated.abv} (${updated.folderName}).`);
    } catch (err) {
      if (isCommandError(err)) {
        setAbvServerError(err.fieldErrors[0]?.message ?? err.message);
      } else {
        setAbvServerError("Couldn't update abbreviation.");
      }
    } finally {
      setAbvBusy(false);
    }
  }

  function validateSubEdit(currentFolderName: string): string | null {
    const idErr = validateId(subRenameIdValue, "Enter a sub-project ID.");
    if (idErr) return idErr;
    const nameErr = validateSubProjectName(subRenameValue);
    if (nameErr) return nameErr;

    const idLower = sanitizeSpaces(subRenameIdValue).value.toLowerCase();
    const curLower = currentFolderName.normalize("NFC").toLowerCase();
    const dupId = project.subProjects.some(
      (sp) =>
        sp.folderName.normalize("NFC").toLowerCase() !== curLower &&
        sp.subId.trim().length > 0 &&
        sp.subId.normalize("NFC").toLowerCase() === idLower,
    );
    if (dupId) return "That ID is already used in this project.";

    const candidateFolder = formatSubProjectFolderName(
      subRenameIdValue,
      subRenameValue,
    ).toLowerCase();
    const dupFolder = project.subProjects.some(
      (sp) =>
        sp.folderName.normalize("NFC").toLowerCase() !== curLower &&
        sp.folderName.normalize("NFC").toLowerCase() === candidateFolder,
    );
    if (dupFolder) return "That sub-project folder is already used in this project.";
    return null;
  }

  async function handleSubRenameSubmit(e: FormEvent, folderName: string) {
    e.preventDefault();
    setSubRenameTouched(true);
    setSubRenameServerError(null);
    const clientErr = validateSubEdit(folderName);
    if (clientErr) return;
    if (subRenamingBusy) return;

    setSubRenamingBusy(true);
    try {
      await renameSubproject(
        project.uuid,
        folderName,
        subRenameValue,
        subRenameIdValue,
      );
      setEditingSubFolder(null);
      await onUpdated();
    } catch (err) {
      if (isCommandError(err)) {
        setSubRenameServerError(err.fieldErrors[0]?.message ?? err.message);
      } else {
        setSubRenameServerError("Couldn't update sub-project.");
      }
    } finally {
      setSubRenamingBusy(false);
    }
  }

  async function handleConfirmDeleteFromDisk() {
    if (removing) return;
    setRemoving(true);
    setConfirmDeleteDiskOpen(false);
    try {
      await deleteProject(project.uuid);
      await onRemoved();
    } catch (err) {
      setBannerError(
        isCommandError(err)
          ? err
          : {
              message: "Couldn't delete project folders.",
              path: null,
              fieldErrors: [],
            },
      );
    } finally {
      setRemoving(false);
    }
  }

  async function handleConfirmDeleteSub() {
    if (!confirmDeleteSub || removing) return;
    const target = confirmDeleteSub;
    setRemoving(true);
    setConfirmDeleteSub(null);
    setBannerError(null);
    setInlineSuccess(null);
    try {
      await deleteSubproject(project.uuid, target.folderName);
      await onUpdated();
      setInlineSuccess(`Deleted "${target.name}" (${target.folderName}).`);
    } catch (err) {
      setBannerError(
        isCommandError(err)
          ? err
          : {
              message: "Couldn't delete sub-project.",
              path: null,
              fieldErrors: [],
            },
      );
    } finally {
      setRemoving(false);
    }
  }

  async function handleRecreateProject() {
    if (repairBusy) return;
    setBannerError(null);
    setInlineSuccess(null);
    setRepairBusy(true);
    try {
      await recreateProjectFolders(project.uuid);
      await onUpdated();
      setInlineSuccess(`Created project folder ${project.folderName}.`);
    } catch (err) {
      setBannerError(
        isCommandError(err)
          ? err
          : {
              message: "Couldn't create project folder.",
              path: null,
              fieldErrors: [],
            },
      );
    } finally {
      setRepairBusy(false);
    }
  }

  async function handleRecreateSubproject(folderName: string, name: string) {
    if (repairBusy) return;
    setBannerError(null);
    setInlineSuccess(null);
    setRepairBusy(true);
    try {
      await recreateSubprojectFolders(project.uuid, folderName);
      await onUpdated();
      setInlineSuccess(`Created sub-project folder "${name}" (${folderName}).`);
    } catch (err) {
      setBannerError(
        isCommandError(err)
          ? err
          : {
              message: "Couldn't create sub-project folder.",
              path: null,
              fieldErrors: [],
            },
      );
    } finally {
      setRepairBusy(false);
    }
  }

  async function handleCreateMissing() {
    if (repairBusy) return;
    setBannerError(null);
    setInlineSuccess(null);
    setRepairBusy(true);
    try {
      const prevExisting = status?.totalExisting ?? 0;
      const nextStatus = await createMissingFolders(project.uuid);
      setStatus(nextStatus);
      await onUpdated();
      const restored = Math.max(0, nextStatus.totalExisting - prevExisting);
      setInlineSuccess(
        restored > 0
          ? `${restored} missing folders created.`
          : "Missing folders checked and verified.",
      );
    } catch (err) {
      setBannerError(
        isCommandError(err)
          ? err
          : {
              message: "Couldn't create missing folders.",
              path: null,
              fieldErrors: [],
            },
      );
    } finally {
      setRepairBusy(false);
    }
  }

  const projectIsMissing = Boolean(project.missing || status?.projectMissing);
  const foldersMissing =
    status !== null && status.totalExisting < status.totalExpected;
  const repairableMissing =
    status !== null &&
    !projectIsMissing &&
    status.subProjects.some((sp) => !sp.missing && sp.existing < sp.expected);

  const statusByFolder = useMemo(() => {
    const map = new Map<
      string,
      { expected: number; existing: number; extra: number; missing: boolean }
    >();
    if (status) {
      for (const sp of status.subProjects) {
        map.set(sp.folderName, {
          expected: sp.expected,
          existing: sp.existing,
          extra: sp.extra ?? 0,
          missing: Boolean(sp.missing),
        });
      }
    }
    return map;
  }, [status]);

  return (
    <div className="detail-layout">
      <div className="detail-scroll">
        <div className="detail-container">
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

        {projectIsMissing && (
          <div className="error-banner detail-missing-banner" role="alert">
            <AlertTriangle size={15} className="error-banner-icon" />
            <div className="error-banner-content">
              <div>
                This folder can&apos;t be found. It may have been moved or renamed.
              </div>
            </div>
            <button
              type="button"
              className="btn btn-primary detail-missing-remove-btn"
              disabled={repairBusy}
              onClick={() => void handleRecreateProject()}
            >
              {repairBusy ? "Creating..." : "Create"}
            </button>
          </div>
        )}

        {project.namingWarning && !projectIsMissing && (
          <div className="naming-warning-banner" role="status">
            <AlertTriangle size={14} className="error-banner-icon" />
            <span>
              {project.namingWarning}. Click the pencil icons below to set ID &amp; Abbreviation.
            </span>
          </div>
        )}

        <div className="detail-header">
          {renamingOpen ? (
            <form className="detail-rename-form" onSubmit={handleRenameSubmit} noValidate>
              <div className="detail-rename-row">
                <input
                  aria-label="Project name"
                  type="text"
                  autoFocus
                  autoComplete="off"
                  autoCorrect="off"
                  autoCapitalize="off"
                  spellCheck={false}
                  className={`text-input${renameError ? " has-error" : ""}`}
                  value={renameValue}
                  placeholder="e.g. Marina Heights"
                  onChange={(e) => {
                    const el = e.currentTarget;
                    const pos = el.selectionStart;
                    const next = capitalizeLiveWords(el.value);
                    setRenameValue(next);
                    setRenameServerError(null);
                    if (pos !== null && next.length === el.value.length) {
                      requestAnimationFrame(() => {
                        if (document.activeElement === el) {
                          el.setSelectionRange(pos, pos);
                        }
                      });
                    }
                  }}
                  onKeyDown={(e) => {
                    if (e.key === "Escape") setRenamingOpen(false);
                  }}
                  onBlur={() => setRenameTouched(true)}
                />
                <button
                  type="submit"
                  className="btn btn-primary btn-inline-icon"
                  aria-label="Save project"
                  title="Save"
                  disabled={renamingBusy}
                >
                  <Check size={14} />
                </button>
                <button
                  type="button"
                  className="btn btn-secondary btn-inline-icon"
                  aria-label="Cancel"
                  title="Cancel"
                  onClick={() => setRenamingOpen(false)}
                >
                  <X size={14} />
                </button>
              </div>
              {renameError && <span className="field-error">{renameError}</span>}
            </form>
          ) : (
            <div className="detail-title-group">
              <h1 className="screen-title">{project.name}</h1>
              <div className="detail-actions-menu-wrap" ref={menuRef}>
                <button
                  type="button"
                  className={`btn-more-actions${menuOpen ? " is-open" : ""}`}
                  aria-label="Project options"
                  aria-expanded={menuOpen}
                  aria-haspopup="menu"
                  onClick={() => setMenuOpen((prev) => !prev)}
                >
                  <MoreHorizontal size={15} />
                </button>
                {menuOpen && (
                  <div className="detail-actions-menu" role="menu">
                    <button
                      type="button"
                      className="detail-actions-menu-item"
                      role="menuitem"
                      onClick={() => {
                        setMenuOpen(false);
                        openRename();
                      }}
                    >
                      <Pencil size={13} />
                      <span>Rename</span>
                    </button>
                    <button
                      type="button"
                      className="detail-actions-menu-item is-danger"
                      role="menuitem"
                      onClick={() => {
                        setMenuOpen(false);
                        setConfirmDeleteDiskOpen(true);
                      }}
                    >
                      <Trash2 size={13} />
                      <span>Delete project</span>
                    </button>
                  </div>
                )}
              </div>
            </div>
          )}

          <div className="detail-header-actions">
            <button
              type="button"
              className={`btn btn-secondary${treeOpen ? " is-active" : ""}`}
              disabled={projectIsMissing}
              onClick={() => setTreeOpen((prev) => !prev)}
            >
              <FolderTree size={14} />
              Folder tree
            </button>
            <button
              type="button"
              className="btn btn-secondary"
              disabled={projectIsMissing}
              onClick={handleOpenFinder}
            >
              <Folder size={14} />
              {fileManagerLabel()}
            </button>
          </div>
        </div>

        <div className="info-grid">
          <div className="info-item">
            <span className="info-label">Project ID</span>
            {editingIdOpen ? (
              <form
                className="info-inline-form"
                onSubmit={(e) => void handleProjectIdSubmit(e)}
                noValidate
              >
                <div className="info-inline-row">
                  <input
                    aria-label="Project ID"
                    type="text"
                    autoFocus
                    autoComplete="off"
                    autoCorrect="off"
                    autoCapitalize="off"
                    spellCheck={false}
                    className={`text-input info-inline-input${
                      idServerError ||
                      (idTouched && validateId(projectIdValue, "Enter a project ID."))
                        ? " has-error"
                        : ""
                    }`}
                    value={projectIdValue}
                    onChange={(e) => {
                      setProjectIdValue(e.target.value);
                      setIdServerError(null);
                    }}
                    onKeyDown={(e) => {
                      if (e.key === "Escape") setEditingIdOpen(false);
                    }}
                    onBlur={() => setIdTouched(true)}
                  />
                  <button
                    type="submit"
                    className="btn btn-primary info-inline-icon"
                    aria-label="Save project ID"
                    title="Save"
                    disabled={idBusy}
                  >
                    <Check size={13} />
                  </button>
                  <button
                    type="button"
                    className="btn btn-secondary info-inline-icon"
                    aria-label="Cancel"
                    title="Cancel"
                    onClick={() => setEditingIdOpen(false)}
                  >
                    <X size={13} />
                  </button>
                </div>
                {(idServerError ||
                  (idTouched && validateId(projectIdValue, "Enter a project ID."))) && (
                  <span className="field-error">
                    {idServerError ?? validateId(projectIdValue, "Enter a project ID.")}
                  </span>
                )}
              </form>
            ) : (
              <div className="info-value-editable">
                <span className="info-value">{project.projectId}</span>
                {!projectIsMissing && (
                  <button
                    type="button"
                    className="btn-row-rename"
                    aria-label="Edit project ID"
                    title="Edit project ID"
                    onClick={() => {
                      setIdServerError(null);
                      setIdTouched(false);
                      setProjectIdValue(project.projectId);
                      setEditingIdOpen(true);
                    }}
                  >
                    <Pencil size={12} />
                  </button>
                )}
              </div>
            )}
          </div>
          <div className="info-item">
            <span className="info-label">Abbreviation</span>
            {editingAbvOpen ? (
              <form
                className="info-inline-form"
                onSubmit={(e) => void handleAbvSubmit(e)}
                noValidate
              >
                <div className="info-inline-row">
                  <input
                    aria-label="Abbreviation"
                    type="text"
                    autoFocus
                    autoComplete="off"
                    autoCorrect="off"
                    autoCapitalize="off"
                    spellCheck={false}
                    maxLength={8}
                    className={`text-input info-inline-input info-inline-abv${
                      abvServerError || (abvTouched && validateAbv(abvValue))
                        ? " has-error"
                        : ""
                    }`}
                    value={abvValue}
                    onChange={(e) => {
                      const el = e.currentTarget;
                      const pos = el.selectionStart;
                      const next = el.value.toUpperCase();
                      setAbvValue(next);
                      setAbvServerError(null);
                      if (pos !== null && next.length === el.value.length) {
                        requestAnimationFrame(() => {
                          if (document.activeElement === el) {
                            el.setSelectionRange(pos, pos);
                          }
                        });
                      }
                    }}
                    onKeyDown={(e) => {
                      if (e.key === "Escape") setEditingAbvOpen(false);
                    }}
                    onBlur={() => setAbvTouched(true)}
                  />
                  <button
                    type="submit"
                    className="btn btn-primary info-inline-icon"
                    aria-label="Save abbreviation"
                    title="Save"
                    disabled={abvBusy}
                  >
                    <Check size={13} />
                  </button>
                  <button
                    type="button"
                    className="btn btn-secondary info-inline-icon"
                    aria-label="Cancel"
                    title="Cancel"
                    onClick={() => setEditingAbvOpen(false)}
                  >
                    <X size={13} />
                  </button>
                </div>
                {(abvServerError || (abvTouched && validateAbv(abvValue))) && (
                  <span className="field-error">
                    {abvServerError ?? validateAbv(abvValue)}
                  </span>
                )}
              </form>
            ) : (
              <div className="info-value-editable">
                <span className="info-value">{project.abv}</span>
                {!projectIsMissing && (
                  <button
                    type="button"
                    className="btn-row-rename"
                    aria-label="Edit abbreviation"
                    title="Edit abbreviation"
                    onClick={() => {
                      setAbvServerError(null);
                      setAbvTouched(false);
                      setAbvValue(project.abv);
                      setEditingAbvOpen(true);
                    }}
                  >
                    <Pencil size={12} />
                  </button>
                )}
              </div>
            )}
          </div>
          <div className="info-item">
            <span className="info-label">Created</span>
            <span className="info-value">
              {formatCreatedDate(project.createdAt)}
            </span>
          </div>
          <div className="info-item">
            <span className="info-label">Folder name</span>
            <span className="info-value is-mono">{project.folderName}</span>
          </div>
          <div className="info-item">
            <span className="info-label">Sub-projects</span>
            <span className="info-value">{project.subProjects.length}</span>
          </div>
          <div className="info-item">
            <span className="info-label">Folders</span>
            <span
              className={`info-value${foldersMissing || projectIsMissing ? " is-danger" : ""}`}
            >
              {status ? (
                projectIsMissing ? (
                  "Can't find folder"
                ) : (
                  <>
                    {status.totalExisting} of {status.totalExpected}
                    {status.totalExtra > 0 && (
                      <span className="count-extra">
                        {" "}
                        · {status.totalExtra} extra
                      </span>
                    )}
                  </>
                )
              ) : (
                "—"
              )}
            </span>
          </div>
        </div>

        <div className="subprojects-header-row">
          <h2 className="section-heading">Sub-projects</h2>
          <div className="subprojects-header-actions">
            {repairableMissing && (
              <button
                type="button"
                className="btn btn-secondary"
                disabled={repairBusy}
                onClick={handleCreateMissing}
              >
                Create missing folders
              </button>
            )}
            {!addingOpen && !projectIsMissing && (
              <button
                type="button"
                className="btn btn-secondary subprojects-add-btn"
                onClick={() => {
                  setInlineSuccess(null);
                  setBannerError(null);
                  setAddingOpen(true);
                }}
              >
                <Plus size={14} />
                Add sub-project
              </button>
            )}
          </div>
        </div>

        {inlineSuccess && (
          <div className="inline-success-banner" role="status">
            <Check size={15} />
            <span>{inlineSuccess}</span>
          </div>
        )}

        {addingOpen && (
          <form
            className="add-subproject-inline"
            onSubmit={handleAddSubmit}
            noValidate
          >
            <div className="add-subproject-headers">
              <span className="subproject-col-heading">ID</span>
              <span className="subproject-col-heading">Name</span>
              <span aria-hidden="true" />
              <span aria-hidden="true" />
            </div>

            <div className="add-subproject-fields">
              <input
                aria-label="Sub-project ID"
                type="text"
                autoFocus
                autoComplete="off"
                autoCorrect="off"
                autoCapitalize="off"
                spellCheck={false}
                className={`text-input${subIdError ? " has-error" : ""}`}
                placeholder="e.g. 103"
                value={subId}
                onChange={(e) => {
                  setSubId(e.target.value);
                  clearServerError("subId");
                }}
                onKeyDown={(e) => {
                  if (e.key === "Escape") resetInlineForm();
                }}
                onBlur={() =>
                  setTouched((prev) => ({ ...prev, subId: true }))
                }
              />

              <input
                aria-label="Sub-project name"
                type="text"
                autoComplete="off"
                autoCorrect="off"
                autoCapitalize="off"
                spellCheck={false}
                className={`text-input${subNameError ? " has-error" : ""}`}
                placeholder="e.g. Tower C"
                value={subName}
                onChange={(e) => {
                  const el = e.currentTarget;
                  const pos = el.selectionStart;
                  const next = capitalizeLiveWords(el.value);
                  setSubName(next);
                  clearServerError("name");
                  if (pos !== null && next.length === el.value.length) {
                    requestAnimationFrame(() => {
                      if (document.activeElement === el) {
                        el.setSelectionRange(pos, pos);
                      }
                    });
                  }
                }}
                onKeyDown={(e) => {
                  if (e.key === "Escape") resetInlineForm();
                }}
                onBlur={() => setTouched((prev) => ({ ...prev, name: true }))}
              />

              <button
                type="submit"
                className="btn btn-primary"
                disabled={addingBusy}
              >
                {addingBusy ? "Adding..." : "Add"}
              </button>
              <button
                type="button"
                className="btn btn-secondary"
                disabled={addingBusy}
                onClick={resetInlineForm}
              >
                Cancel
              </button>
            </div>

            {(subIdError || subNameError) && (
              <div className="subproject-row-errors">
                {subIdError && <span className="field-error">{subIdError}</span>}
                {subNameError && (
                  <span className="field-error">{subNameError}</span>
                )}
              </div>
            )}
          </form>
        )}

        <div className="detail-subprojects-table">
          <div className="detail-subprojects-header">
            <span>ID</span>
            <span>Name</span>
            <span>Folder</span>
            <span aria-hidden="true" />
          </div>
          {project.subProjects.length === 0 ? (
            <div className="detail-subprojects-empty">
              No sub-projects yet. Click &ldquo;Add sub-project&rdquo; above to create one.
            </div>
          ) : (
            project.subProjects.map((sp) => {
              const counts = statusByFolder.get(sp.folderName);
              const spMissingFolder = Boolean(sp.missing || counts?.missing);
              const isEditing = editingSubFolder === sp.folderName;
              const rowRenameErr = isEditing
                ? subRenameServerError ??
                  (subRenameTouched ? validateSubEdit(sp.folderName) : null)
                : null;

              return (
                <div key={sp.folderName} className="detail-subproject-row">
                  {isEditing ? (
                    <form
                      className="sub-rename-form"
                      onSubmit={(e) => void handleSubRenameSubmit(e, sp.folderName)}
                      noValidate
                    >
                      <div className="sub-rename-row">
                        <input
                          aria-label={`Edit ID for ${sp.name}`}
                          type="text"
                          autoComplete="off"
                          autoCorrect="off"
                          autoCapitalize="off"
                          spellCheck={false}
                          placeholder="ID"
                          className={`text-input sub-edit-id-input${rowRenameErr ? " has-error" : ""}`}
                          value={subRenameIdValue}
                          onChange={(e) => {
                            setSubRenameIdValue(e.target.value);
                            setSubRenameServerError(null);
                          }}
                          onKeyDown={(e) => {
                            if (e.key === "Escape") setEditingSubFolder(null);
                          }}
                          onBlur={() => setSubRenameTouched(true)}
                        />
                        <input
                          aria-label={`Rename ${sp.name}`}
                          type="text"
                          autoFocus
                          autoComplete="off"
                          autoCorrect="off"
                          autoCapitalize="off"
                          spellCheck={false}
                          placeholder="Sub-project name"
                          className={`text-input${rowRenameErr ? " has-error" : ""}`}
                          value={subRenameValue}
                          onChange={(e) => {
                            const el = e.currentTarget;
                            const pos = el.selectionStart;
                            const next = capitalizeLiveWords(el.value);
                            setSubRenameValue(next);
                            setSubRenameServerError(null);
                            if (pos !== null && next.length === el.value.length) {
                              requestAnimationFrame(() => {
                                if (document.activeElement === el) {
                                  el.setSelectionRange(pos, pos);
                                }
                              });
                            }
                          }}
                          onKeyDown={(e) => {
                            if (e.key === "Escape") setEditingSubFolder(null);
                          }}
                          onBlur={() => setSubRenameTouched(true)}
                        />
                        <button
                          type="submit"
                          className="btn btn-primary btn-inline-icon"
                          aria-label="Save sub-project"
                          title="Save"
                          disabled={subRenamingBusy}
                        >
                          <Check size={14} />
                        </button>
                        <button
                          type="button"
                          className="btn btn-secondary btn-inline-icon"
                          aria-label="Cancel"
                          title="Cancel"
                          disabled={subRenamingBusy}
                          onClick={() => setEditingSubFolder(null)}
                        >
                          <X size={14} />
                        </button>
                      </div>
                      {rowRenameErr && (
                        <span className="field-error">{rowRenameErr}</span>
                      )}
                    </form>
                  ) : (
                    <>
                      <span className="detail-sub-id">{sp.subId}</span>
                      <span className="detail-sub-name-cell">
                        <span className="detail-sub-name-text" title={sp.name}>
                          {sp.name}
                        </span>
                        {sp.namingWarning && (
                          <span className="naming-warning-pill" title={sp.namingWarning}>
                            !
                          </span>
                        )}
                      </span>
                      <span
                        className={`detail-sub-folder${spMissingFolder ? " is-danger" : ""}`}
                        title={spMissingFolder ? "Can't find folder" : sp.folderName}
                      >
                        {spMissingFolder ? "Can't find folder" : sp.folderName}
                      </span>
                      <div className="detail-row-actions">
                        {spMissingFolder && (
                          <button
                            type="button"
                            className="btn btn-secondary btn-inline-create"
                            disabled={repairBusy}
                            onClick={() => void handleRecreateSubproject(sp.folderName, sp.name)}
                          >
                            Create
                          </button>
                        )}
                        <button
                          type="button"
                          className="btn-row-rename"
                          aria-label={`Edit ${sp.name}`}
                          title="Edit sub-project"
                          onClick={() => {
                            setSubRenameServerError(null);
                            setSubRenameTouched(false);
                            setSubRenameIdValue(sp.subId);
                            setSubRenameValue(capitalizeLiveWords(sp.name));
                            setEditingSubFolder(sp.folderName);
                          }}
                        >
                          <Pencil size={12} />
                        </button>
                        <button
                          type="button"
                          className="btn-row-rename is-danger"
                          aria-label={`Delete ${sp.name}`}
                          title="Move sub-project folder to Trash"
                          onClick={() =>
                            setConfirmDeleteSub({
                              folderName: sp.folderName,
                              name: sp.name,
                            })
                          }
                        >
                          <Trash2 size={12} />
                        </button>
                      </div>
                    </>
                  )}
                </div>
              );
            })
          )}
        </div>

        {status && status.extraFolders.length > 0 && (
          <div className="detail-extra-panel">
            <div className="detail-extra-header">
              <span className="detail-extra-title">Other folders in project</span>
              <span className="detail-extra-hint">
                Name as ID_Name (e.g. 103_Test) to add as a sub-project
              </span>
            </div>
            <div className="detail-extra-list">
              {status.extraFolders.map((folder) => (
                <span key={folder} className="detail-extra-chip" title={folder}>
                  {folder}
                </span>
              ))}
            </div>
          </div>
        )}

        {confirmDeleteDiskOpen && (
          <div
            className="dialog-backdrop"
            onClick={() => setConfirmDeleteDiskOpen(false)}
          >
            <div
              className="dialog-card"
              role="dialog"
              aria-modal="true"
              aria-labelledby="delete-project-dialog-title"
              onClick={(e) => e.stopPropagation()}
            >
              <h2 id="delete-project-dialog-title" className="dialog-title">
                Delete &ldquo;{project.name}&rdquo;?
              </h2>
              <p className="dialog-message">
                This moves {project.folderName} and all folders and files inside
                it to your Trash / Recycle Bin.
              </p>
              <div className="dialog-actions">
                <button
                  type="button"
                  autoFocus
                  className="btn btn-secondary"
                  disabled={removing}
                  onClick={() => setConfirmDeleteDiskOpen(false)}
                >
                  Cancel
                </button>
                <button
                  type="button"
                  className="btn btn-danger"
                  disabled={removing}
                  onClick={handleConfirmDeleteFromDisk}
                >
                  {removing ? "Deleting..." : "Move to Trash"}
                </button>
              </div>
            </div>
          </div>
        )}

        {confirmDeleteSub && (
          <div
            className="dialog-backdrop"
            onClick={() => setConfirmDeleteSub(null)}
          >
            <div
              className="dialog-card"
              role="dialog"
              aria-modal="true"
              aria-labelledby="delete-sub-dialog-title"
              onClick={(e) => e.stopPropagation()}
            >
              <h2 id="delete-sub-dialog-title" className="dialog-title">
                Delete &ldquo;{confirmDeleteSub.name}&rdquo;?
              </h2>
              <p className="dialog-message">
                This moves the folder {confirmDeleteSub.folderName} and
                everything inside it to your Trash / Recycle Bin.
              </p>
              <div className="dialog-actions">
                <button
                  type="button"
                  autoFocus
                  className="btn btn-secondary"
                  disabled={removing}
                  onClick={() => setConfirmDeleteSub(null)}
                >
                  Cancel
                </button>
                <button
                  type="button"
                  className="btn btn-danger"
                  disabled={removing}
                  onClick={handleConfirmDeleteSub}
                >
                  {removing ? "Deleting..." : "Move to Trash"}
                </button>
              </div>
            </div>
          </div>
        )}
        </div>
      </div>

      {treeOpen && !projectIsMissing && (
        <aside className="preview-column">
          <div className="preview-header">
            <span className="preview-header-title">Folder tree</span>
            <div className="preview-header-meta">
              <span className="preview-count">
                {diskTree ? `${diskTree.totalFolders} folders` : ""}
              </span>
              <button
                type="button"
                className="preview-close-btn"
                aria-label="Close folder tree"
                title="Close"
                onClick={() => setTreeOpen(false)}
              >
                <X size={13} />
              </button>
            </div>
          </div>
          <div className="preview-tree-scroll">
            {treeLoading && !diskTree ? (
              <div className="sidebar-empty">Loading folders...</div>
            ) : treeError ? (
              <div className="field-error" style={{ padding: "4px 8px" }}>
                {treeError}
              </div>
            ) : diskTree ? (
              <FolderTreeNode
                node={diskTree.root}
                depth={0}
                nodePath="root"
                overrides={treeOverrides}
                onToggle={handleToggleTreeNode}
              />
            ) : null}
          </div>
        </aside>
      )}
    </div>
  );
}
