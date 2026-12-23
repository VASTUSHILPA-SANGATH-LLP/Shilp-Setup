import { useEffect, useState } from "react";
import {
  ArrowDown,
  ArrowUp,
  Check,
  ChevronDown,
  ChevronRight,
  Folder,
  Pencil,
  Plus,
  RotateCcw,
  Trash2,
  X,
} from "lucide-react";
import {
  getTemplateNodes,
  isCommandError,
  resetCustomTemplate,
  saveCustomTemplate,
  TemplateNode,
} from "../lib/api";
import { formatFolderWords, validateFolderSegment } from "../lib/validation";

interface TemplateModalProps {
  onClose: () => void;
  onSaved: () => void;
}

function updateNodeAt(
  nodes: TemplateNode[],
  path: number[],
  updater: (node: TemplateNode) => TemplateNode | null,
): TemplateNode[] {
  if (path.length === 0) return nodes;
  const [head, ...rest] = path;
  const out: TemplateNode[] = [];
  for (let i = 0; i < nodes.length; i++) {
    if (i !== head) {
      out.push(nodes[i]);
      continue;
    }
    if (rest.length === 0) {
      const next = updater(nodes[i]);
      if (next) out.push(next);
    } else {
      out.push({
        ...nodes[i],
        children: updateNodeAt(nodes[i].children, rest, updater),
      });
    }
  }
  return out;
}

function moveSiblingAt(
  nodes: TemplateNode[],
  path: number[],
  delta: -1 | 1,
): TemplateNode[] {
  if (path.length === 0) return nodes;
  const [head, ...rest] = path;
  if (rest.length === 0) {
    const target = head + delta;
    if (target < 0 || target >= nodes.length) return nodes;
    const copy = [...nodes];
    const [item] = copy.splice(head, 1);
    copy.splice(target, 0, item);
    return copy;
  }
  return nodes.map((n, i) =>
    i === head ? { ...n, children: moveSiblingAt(n.children, rest, delta) } : n,
  );
}

function validateSiblingName(
  raw: string,
  siblings: TemplateNode[],
  skipIndex?: number,
): string | null {
  const segErr = validateFolderSegment(raw);
  if (segErr) return segErr;
  const norm = formatFolderWords(raw);
  if (!norm) return "Enter a valid folder name.";
  const key = norm.normalize("NFC").toLowerCase();
  const dup = siblings.some(
    (s, i) =>
      i !== skipIndex &&
      formatFolderWords(s.name).normalize("NFC").toLowerCase() === key,
  );
  if (dup) return `A sibling folder named "${norm}" already exists here.`;
  return null;
}

export function TemplateModal({ onClose, onSaved }: TemplateModalProps) {
  const [nodes, setNodes] = useState<TemplateNode[]>([]);
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);
  const [err, setErr] = useState<string | null>(null);
  const [newTopName, setNewTopName] = useState("");
  const [editingPath, setEditingPath] = useState<string | null>(null);
  const [editingValue, setEditingValue] = useState("");
  const [addingPath, setAddingPath] = useState<string | null>(null);
  const [addingValue, setAddingValue] = useState("");
  const [collapsed, setCollapsed] = useState<Record<string, boolean>>({});
  const [confirmReset, setConfirmReset] = useState(false);

  useEffect(() => {
    getTemplateNodes()
      .then((res) => setNodes(res))
      .catch((e) => setErr(isCommandError(e) ? e.message : "Couldn't load template."))
      .finally(() => setLoading(false));
  }, []);

  useEffect(() => {
    function handleKeyDown(e: KeyboardEvent) {
      if (e.key === "Escape") {
        if (editingPath || addingPath) {
          setEditingPath(null);
          setAddingPath(null);
        } else {
          onClose();
        }
      }
    }
    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [editingPath, addingPath, onClose]);

  async function handleSave() {
    if (saving) return;
    if (nodes.length === 0) {
      setErr("Template must contain at least one folder.");
      return;
    }
    setSaving(true);
    setErr(null);
    try {
      const saved = await saveCustomTemplate(nodes);
      setNodes(saved);
      onSaved();
      onClose();
    } catch (e) {
      setErr(isCommandError(e) ? e.message : "Couldn't save template.");
    } finally {
      setSaving(false);
    }
  }

  async function handleReset() {
    if (saving) return;
    if (!confirmReset) {
      setConfirmReset(true);
      return;
    }
    setSaving(true);
    setErr(null);
    setConfirmReset(false);
    try {
      const def = await resetCustomTemplate();
      setNodes(def);
      setEditingPath(null);
      setAddingPath(null);
      onSaved();
    } catch (e) {
      setErr(isCommandError(e) ? e.message : "Couldn't reset template.");
    } finally {
      setSaving(false);
    }
  }

  function addTopLevel() {
    const validationErr = validateSiblingName(newTopName, nodes);
    if (validationErr) {
      setErr(validationErr);
      return;
    }
    setErr(null);
    setNodes((prev) => [
      ...prev,
      { name: formatFolderWords(newTopName), children: [] },
    ]);
    setNewTopName("");
  }

  function renderNodes(list: TemplateNode[], prefix: number[] = []) {
    return list.map((node, idx) => {
      const path = [...prefix, idx];
      const key = path.join(".");
      const isEditing = editingPath === key;
      const isAdding = addingPath === key;
      const hasChildren = node.children.length > 0;
      const isCollapsed = Boolean(collapsed[key]);

      function commitRename() {
        const validationErr = validateSiblingName(editingValue, list, idx);
        if (validationErr) {
          setErr(validationErr);
          return;
        }
        setErr(null);
        const formatted = formatFolderWords(editingValue);
        setNodes((prev) =>
          updateNodeAt(prev, path, (n) => ({ ...n, name: formatted })),
        );
        setEditingPath(null);
      }

      function commitAddChild() {
        const validationErr = validateSiblingName(addingValue, node.children);
        if (validationErr) {
          setErr(validationErr);
          return;
        }
        setErr(null);
        const formatted = formatFolderWords(addingValue);
        setNodes((prev) =>
          updateNodeAt(prev, path, (n) => ({
            ...n,
            children: [...n.children, { name: formatted, children: [] }],
          })),
        );
        setAddingPath(null);
        setCollapsed((prev) => ({ ...prev, [key]: false }));
      }

      return (
        <div key={key} className="tpl-node-wrap">
          <div className="tpl-node-row" style={{ paddingLeft: `${8 + prefix.length * 16}px` }}>
            {hasChildren ? (
              <button
                type="button"
                className="tree-chevron-btn"
                aria-label={isCollapsed ? "Expand folder" : "Collapse folder"}
                onClick={() =>
                  setCollapsed((prev) => ({ ...prev, [key]: !prev[key] }))
                }
              >
                {isCollapsed ? <ChevronRight size={11} /> : <ChevronDown size={11} />}
              </button>
            ) : (
              <span className="tree-chevron" aria-hidden="true" />
            )}
            <Folder size={13} className="tree-folder-icon" />
            {isEditing ? (
              <div className="tpl-inline-edit">
                <input
                  type="text"
                  autoFocus
                  autoComplete="off"
                  autoCorrect="off"
                  autoCapitalize="off"
                  spellCheck={false}
                  className="text-input tpl-inline-input"
                  value={editingValue}
                  onChange={(e) => {
                    setEditingValue(e.target.value);
                    setErr(null);
                  }}
                  onKeyDown={(e) => {
                    if (e.key === "Escape") {
                      e.stopPropagation();
                      setEditingPath(null);
                    }
                    if (e.key === "Enter") {
                      e.preventDefault();
                      commitRename();
                    }
                  }}
                />
                <button
                  type="button"
                  className="btn btn-primary btn-inline-icon"
                  aria-label="Save name"
                  onClick={commitRename}
                >
                  <Check size={12} />
                </button>
                <button
                  type="button"
                  className="btn btn-secondary btn-inline-icon"
                  aria-label="Cancel"
                  onClick={() => setEditingPath(null)}
                >
                  <X size={12} />
                </button>
              </div>
            ) : (
              <>
                <span
                  className="tpl-node-name"
                  title={node.name}
                  onDoubleClick={() => {
                    setAddingPath(null);
                    setEditingPath(key);
                    setEditingValue(node.name);
                  }}
                >
                  {node.name}
                </span>
                <div className="tpl-node-actions">
                  <button
                    type="button"
                    className="btn-row-rename"
                    title="Move up"
                    aria-label="Move up"
                    disabled={idx === 0}
                    onClick={() => setNodes((prev) => moveSiblingAt(prev, path, -1))}
                  >
                    <ArrowUp size={11} />
                  </button>
                  <button
                    type="button"
                    className="btn-row-rename"
                    title="Move down"
                    aria-label="Move down"
                    disabled={idx === list.length - 1}
                    onClick={() => setNodes((prev) => moveSiblingAt(prev, path, 1))}
                  >
                    <ArrowDown size={11} />
                  </button>
                  <button
                    type="button"
                    className="btn-row-rename"
                    title="Rename folder"
                    aria-label="Rename folder"
                    onClick={() => {
                      setAddingPath(null);
                      setEditingPath(key);
                      setEditingValue(node.name);
                    }}
                  >
                    <Pencil size={12} />
                  </button>
                  <button
                    type="button"
                    className="btn-row-rename"
                    title="Add subfolder"
                    aria-label="Add subfolder"
                    onClick={() => {
                      setEditingPath(null);
                      setAddingPath(key);
                      setAddingValue("");
                    }}
                  >
                    <Plus size={12} />
                  </button>
                  <button
                    type="button"
                    className="btn-row-rename is-danger"
                    title="Remove from template"
                    aria-label="Remove from template"
                    onClick={() => {
                      setEditingPath(null);
                      setAddingPath(null);
                      setNodes((prev) => updateNodeAt(prev, path, () => null));
                    }}
                  >
                    <Trash2 size={12} />
                  </button>
                </div>
              </>
            )}
          </div>

          {isAdding && (
            <div
              className="tpl-inline-add"
              style={{ paddingLeft: `${24 + prefix.length * 16}px` }}
            >
              <input
                type="text"
                autoFocus
                autoComplete="off"
                autoCorrect="off"
                autoCapitalize="off"
                spellCheck={false}
                className="text-input tpl-inline-input"
                placeholder="Subfolder name"
                value={addingValue}
                onChange={(e) => {
                  setAddingValue(e.target.value);
                  setErr(null);
                }}
                onKeyDown={(e) => {
                  if (e.key === "Escape") {
                    e.stopPropagation();
                    setAddingPath(null);
                  }
                  if (e.key === "Enter") {
                    e.preventDefault();
                    commitAddChild();
                  }
                }}
              />
              <button
                type="button"
                className="btn btn-primary btn-inline-icon"
                aria-label="Add subfolder"
                onClick={commitAddChild}
              >
                <Check size={12} />
              </button>
              <button
                type="button"
                className="btn btn-secondary btn-inline-icon"
                aria-label="Cancel"
                onClick={() => setAddingPath(null)}
              >
                <X size={12} />
              </button>
            </div>
          )}

          {hasChildren && !isCollapsed && renderNodes(node.children, path)}
        </div>
      );
    });
  }

  return (
    <div className="dialog-backdrop" onClick={onClose}>
      <div
        className="dialog-card template-modal-card"
        role="dialog"
        aria-modal="true"
        aria-labelledby="template-modal-title"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="template-modal-header">
          <div>
            <h2 id="template-modal-title" className="dialog-title">
              Customize Studio Template
            </h2>
            <p className="template-modal-sub">
              Folders created inside every new sub-project
            </p>
          </div>
          <button
            type="button"
            className="btn-row-rename"
            aria-label="Close"
            onClick={onClose}
          >
            <X size={14} />
          </button>
        </div>

        {err && <div className="field-error" role="alert">{err}</div>}

        <div className="template-modal-add-top">
          <input
            type="text"
            autoComplete="off"
            autoCorrect="off"
            autoCapitalize="off"
            spellCheck={false}
            className="text-input"
            placeholder="Add top-level folder (e.g. 06_Renders)"
            value={newTopName}
            onChange={(e) => {
              setNewTopName(e.target.value);
              setErr(null);
            }}
            onKeyDown={(e) => {
              if (e.key === "Enter") {
                e.preventDefault();
                addTopLevel();
              }
            }}
          />
          <button
            type="button"
            className="btn btn-secondary"
            disabled={!newTopName.trim()}
            onClick={addTopLevel}
          >
            <Plus size={13} />
            Add
          </button>
        </div>

        <div className="template-modal-scroll">
          {loading ? (
            <div className="sidebar-empty">Loading...</div>
          ) : nodes.length === 0 ? (
            <div className="sidebar-empty">No folders in template. Add at least one above.</div>
          ) : (
            renderNodes(nodes)
          )}
        </div>

        <div className="template-modal-footer">
          <button
            type="button"
            className={`btn ${confirmReset ? "btn-danger" : "btn-secondary"}`}
            disabled={saving}
            onClick={() => void handleReset()}
            onBlur={() => setConfirmReset(false)}
          >
            <RotateCcw size={13} />
            {confirmReset ? "Click again to reset" : "Reset to Default"}
          </button>
          <div className="template-modal-footer-right">
            <button type="button" className="btn btn-secondary" onClick={onClose}>
              Cancel
            </button>
            <button
              type="button"
              className="btn btn-primary"
              disabled={saving || nodes.length === 0}
              onClick={() => void handleSave()}
            >
              {saving ? "Saving..." : "Save Template"}
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
