import { useEffect, useState } from "react";
import { Check, Folder, Pencil, Plus, RotateCcw, Trash2, X } from "lucide-react";
import {
  getTemplateNodes,
  isCommandError,
  resetCustomTemplate,
  saveCustomTemplate,
  TemplateNode,
} from "../lib/api";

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

  useEffect(() => {
    getTemplateNodes()
      .then((res) => setNodes(res))
      .catch((e) => setErr(isCommandError(e) ? e.message : "Couldn't load template."))
      .finally(() => setLoading(false));
  }, []);

  async function handleSave() {
    if (saving) return;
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
    setSaving(true);
    setErr(null);
    try {
      const def = await resetCustomTemplate();
      setNodes(def);
      onSaved();
    } catch (e) {
      setErr(isCommandError(e) ? e.message : "Couldn't reset template.");
    } finally {
      setSaving(false);
    }
  }

  function renderNodes(list: TemplateNode[], prefix: number[] = []) {
    return list.map((node, idx) => {
      const path = [...prefix, idx];
      const key = path.join(".");
      const isEditing = editingPath === key;
      const isAdding = addingPath === key;

      return (
        <div key={key} className="tpl-node-wrap">
          <div className="tpl-node-row" style={{ paddingLeft: `${8 + prefix.length * 16}px` }}>
            <Folder size={13} className="tree-folder-icon" />
            {isEditing ? (
              <div className="tpl-inline-edit">
                <input
                  type="text"
                  autoFocus
                  className="text-input tpl-inline-input"
                  value={editingValue}
                  onChange={(e) => setEditingValue(e.target.value)}
                  onKeyDown={(e) => {
                    if (e.key === "Escape") setEditingPath(null);
                    if (e.key === "Enter" && editingValue.trim()) {
                      setNodes((prev) =>
                        updateNodeAt(prev, path, (n) => ({
                          ...n,
                          name: editingValue.trim(),
                        })),
                      );
                      setEditingPath(null);
                    }
                  }}
                />
                <button
                  type="button"
                  className="btn btn-primary btn-inline-icon"
                  onClick={() => {
                    if (!editingValue.trim()) return;
                    setNodes((prev) =>
                      updateNodeAt(prev, path, (n) => ({
                        ...n,
                        name: editingValue.trim(),
                      })),
                    );
                    setEditingPath(null);
                  }}
                >
                  <Check size={12} />
                </button>
                <button
                  type="button"
                  className="btn btn-secondary btn-inline-icon"
                  onClick={() => setEditingPath(null)}
                >
                  <X size={12} />
                </button>
              </div>
            ) : (
              <>
                <span
                  className="tpl-node-name"
                  onDoubleClick={() => {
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
                    title="Rename folder"
                    onClick={() => {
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
                    onClick={() => {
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
                    onClick={() => setNodes((prev) => updateNodeAt(prev, path, () => null))}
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
                className="text-input tpl-inline-input"
                placeholder="Subfolder name"
                value={addingValue}
                onChange={(e) => setAddingValue(e.target.value)}
                onKeyDown={(e) => {
                  if (e.key === "Escape") setAddingPath(null);
                  if (e.key === "Enter" && addingValue.trim()) {
                    setNodes((prev) =>
                      updateNodeAt(prev, path, (n) => ({
                        ...n,
                        children: [
                          ...n.children,
                          { name: addingValue.trim(), children: [] },
                        ],
                      })),
                    );
                    setAddingPath(null);
                  }
                }}
              />
              <button
                type="button"
                className="btn btn-primary btn-inline-icon"
                onClick={() => {
                  if (!addingValue.trim()) return;
                  setNodes((prev) =>
                    updateNodeAt(prev, path, (n) => ({
                      ...n,
                      children: [
                        ...n.children,
                        { name: addingValue.trim(), children: [] },
                      ],
                    })),
                  );
                  setAddingPath(null);
                }}
              >
                <Check size={12} />
              </button>
              <button
                type="button"
                className="btn btn-secondary btn-inline-icon"
                onClick={() => setAddingPath(null)}
              >
                <X size={12} />
              </button>
            </div>
          )}

          {node.children.length > 0 && renderNodes(node.children, path)}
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
        onClick={(e) => e.stopPropagation()}
      >
        <div className="template-modal-header">
          <div>
            <h2 className="dialog-title">Customize Studio Template</h2>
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

        {err && <div className="field-error">{err}</div>}

        <div className="template-modal-add-top">
          <input
            type="text"
            className="text-input"
            placeholder="Add top-level folder (e.g. 06_Renders)"
            value={newTopName}
            onChange={(e) => setNewTopName(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "Enter" && newTopName.trim()) {
                setNodes((prev) => [...prev, { name: newTopName.trim(), children: [] }]);
                setNewTopName("");
              }
            }}
          />
          <button
            type="button"
            className="btn btn-secondary"
            disabled={!newTopName.trim()}
            onClick={() => {
              if (!newTopName.trim()) return;
              setNodes((prev) => [...prev, { name: newTopName.trim(), children: [] }]);
              setNewTopName("");
            }}
          >
            <Plus size={13} />
            Add
          </button>
        </div>

        <div className="template-modal-scroll">
          {loading ? <div className="sidebar-empty">Loading...</div> : renderNodes(nodes)}
        </div>

        <div className="template-modal-footer">
          <button
            type="button"
            className="btn btn-secondary"
            disabled={saving}
            onClick={handleReset}
          >
            <RotateCcw size={13} />
            Reset to Default
          </button>
          <div className="template-modal-footer-right">
            <button type="button" className="btn btn-secondary" onClick={onClose}>
              Cancel
            </button>
            <button
              type="button"
              className="btn btn-primary"
              disabled={saving}
              onClick={handleSave}
            >
              {saving ? "Saving..." : "Save Template"}
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
