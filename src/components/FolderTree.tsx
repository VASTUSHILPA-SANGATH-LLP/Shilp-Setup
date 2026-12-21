import { useState } from "react";
import {
  Check,
  ChevronDown,
  ChevronRight,
  Folder,
  Pencil,
  Plus,
  Trash2,
  X,
} from "lucide-react";
import { PreviewNode } from "../lib/api";

interface FolderTreeNodeProps {
  node: PreviewNode;
  depth: number;
  nodePath: string;
  relPath?: string;
  overrides: Record<string, boolean>;
  onToggle: (path: string, currentlyExpanded: boolean) => void;
  editable?: boolean;
  onRenameFolder?: (relPath: string, newName: string) => Promise<void>;
  onCreateFolder?: (parentRelPath: string, folderName: string) => Promise<void>;
  onDeleteFolder?: (relPath: string, folderName: string) => Promise<void>;
}

export function FolderTreeNode({
  node,
  depth,
  nodePath,
  relPath = "",
  overrides,
  onToggle,
  editable = false,
  onRenameFolder,
  onCreateFolder,
  onDeleteFolder,
}: FolderTreeNodeProps) {
  const [renaming, setRenaming] = useState(false);
  const [renameVal, setRenameVal] = useState(node.name);
  const [addingChild, setAddingChild] = useState(false);
  const [newChildVal, setNewChildVal] = useState("");
  const [busy, setBusy] = useState(false);

  const hasChildren = node.children.length > 0;
  const defaultExpanded = depth <= 1;
  const expanded =
    nodePath in overrides ? overrides[nodePath] : defaultExpanded;
  const depthClass = depth <= 1 ? `depth-${depth}` : depth === 2 ? "depth-2" : "";

  async function submitRename() {
    const clean = renameVal.trim();
    if (!clean || !onRenameFolder || busy) return;
    setBusy(true);
    try {
      await onRenameFolder(relPath, clean);
      setRenaming(false);
    } finally {
      setBusy(false);
    }
  }

  async function submitAddChild() {
    const clean = newChildVal.trim();
    if (!clean || !onCreateFolder || busy) return;
    setBusy(true);
    try {
      await onCreateFolder(relPath, clean);
      setAddingChild(false);
      setNewChildVal("");
      if (!expanded) {
        onToggle(nodePath, false);
      }
    } finally {
      setBusy(false);
    }
  }

  return (
    <div>
      <div
        className={`tree-node-row ${depthClass}${
          node.isPlaceholder ? " is-placeholder" : ""
        }${!hasChildren ? " is-leaf" : ""}`}
        style={{ paddingLeft: `${8 + depth * 14}px` }}
      >
        <button
          type="button"
          className="tree-node-main"
          onClick={() => {
            if (hasChildren) {
              onToggle(nodePath, expanded);
            }
          }}
          tabIndex={hasChildren ? 0 : -1}
        >
          <span className="tree-chevron">
            {hasChildren ? (
              expanded ? (
                <ChevronDown size={11} />
              ) : (
                <ChevronRight size={11} />
              )
            ) : null}
          </span>
          <Folder
            size={13}
            className={`tree-folder-icon${depth <= 1 ? " is-top-level" : ""}`}
          />
          {!renaming && (
            <span className="tree-node-label" title={node.name}>
              {node.name}
            </span>
          )}
        </button>

        {renaming ? (
          <div className="tree-inline-edit" onClick={(e) => e.stopPropagation()}>
            <input
              type="text"
              autoFocus
              className="text-input tree-inline-input"
              value={renameVal}
              onChange={(e) => setRenameVal(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Escape") setRenaming(false);
                if (e.key === "Enter") void submitRename();
              }}
            />
            <button
              type="button"
              className="btn btn-primary tree-inline-btn"
              disabled={busy}
              onClick={() => void submitRename()}
            >
              <Check size={11} />
            </button>
            <button
              type="button"
              className="btn btn-secondary tree-inline-btn"
              onClick={() => setRenaming(false)}
            >
              <X size={11} />
            </button>
          </div>
        ) : (
          editable && (
            <div className="tree-node-actions">
              <button
                type="button"
                className="tree-action-btn"
                title="Add subfolder"
                onClick={(e) => {
                  e.stopPropagation();
                  setAddingChild(true);
                  setNewChildVal("");
                }}
              >
                <Plus size={11} />
              </button>
              {depth > 0 && (
                <>
                  <button
                    type="button"
                    className="tree-action-btn"
                    title="Rename folder"
                    onClick={(e) => {
                      e.stopPropagation();
                      setRenameVal(node.name);
                      setRenaming(true);
                    }}
                  >
                    <Pencil size={11} />
                  </button>
                  <button
                    type="button"
                    className="tree-action-btn is-danger"
                    title="Delete folder"
                    onClick={(e) => {
                      e.stopPropagation();
                      if (onDeleteFolder) void onDeleteFolder(relPath, node.name);
                    }}
                  >
                    <Trash2 size={11} />
                  </button>
                </>
              )}
            </div>
          )
        )}
      </div>

      {addingChild && (
        <div
          className="tree-inline-add"
          style={{ paddingLeft: `${26 + depth * 14}px` }}
        >
          <input
            type="text"
            autoFocus
            className="text-input tree-inline-input"
            placeholder="New folder name"
            value={newChildVal}
            onChange={(e) => setNewChildVal(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "Escape") setAddingChild(false);
              if (e.key === "Enter") void submitAddChild();
            }}
          />
          <button
            type="button"
            className="btn btn-primary tree-inline-btn"
            disabled={busy || !newChildVal.trim()}
            onClick={() => void submitAddChild()}
          >
            <Check size={11} />
          </button>
          <button
            type="button"
            className="btn btn-secondary tree-inline-btn"
            onClick={() => setAddingChild(false)}
          >
            <X size={11} />
          </button>
        </div>
      )}

      {hasChildren &&
        expanded &&
        node.children.map((child, idx) => {
          const childRel = relPath ? `${relPath}/${child.name}` : child.name;
          return (
            <FolderTreeNode
              key={`${nodePath}/${idx}-${child.name}`}
              node={child}
              depth={depth + 1}
              nodePath={`${nodePath}/${idx}-${child.name}`}
              relPath={childRel}
              overrides={overrides}
              onToggle={onToggle}
              editable={editable}
              onRenameFolder={onRenameFolder}
              onCreateFolder={onCreateFolder}
              onDeleteFolder={onDeleteFolder}
            />
          );
        })}
    </div>
  );
}
