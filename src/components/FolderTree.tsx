import { ChevronDown, ChevronRight, Folder } from "lucide-react";
import { PreviewNode } from "../lib/api";

interface FolderTreeNodeProps {
  node: PreviewNode;
  depth: number;
  nodePath: string;
  overrides: Record<string, boolean>;
  onToggle: (path: string, currentlyExpanded: boolean) => void;
}

export function FolderTreeNode({
  node,
  depth,
  nodePath,
  overrides,
  onToggle,
}: FolderTreeNodeProps) {
  const hasChildren = node.children.length > 0;
  const defaultExpanded = depth <= 1;
  const expanded =
    nodePath in overrides ? overrides[nodePath] : defaultExpanded;
  const depthClass = depth <= 1 ? `depth-${depth}` : depth === 2 ? "depth-2" : "";

  return (
    <div>
      <button
        type="button"
        className={`tree-node-row ${depthClass}${
          node.isPlaceholder ? " is-placeholder" : ""
        }${!hasChildren ? " is-leaf" : ""}`}
        style={{ paddingLeft: `${8 + depth * 14}px` }}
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
        <span className="tree-node-label" title={node.name}>
          {node.name}
        </span>
      </button>

      {hasChildren &&
        expanded &&
        node.children.map((child, idx) => (
          <FolderTreeNode
            key={`${nodePath}/${idx}-${child.name}`}
            node={child}
            depth={depth + 1}
            nodePath={`${nodePath}/${idx}-${child.name}`}
            overrides={overrides}
            onToggle={onToggle}
          />
        ))}
    </div>
  );
}
