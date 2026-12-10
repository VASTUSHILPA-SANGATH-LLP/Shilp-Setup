import { FolderPlus } from "lucide-react";

interface EmptyStateProps {
  onNewProject: () => void;
}

export function EmptyState({ onNewProject }: EmptyStateProps) {
  return (
    <div className="empty-state">
      <div className="empty-state-icon">
        <FolderPlus size={27} strokeWidth={1.5} />
      </div>
      <h1 className="screen-title" style={{ marginBottom: 0 }}>
        Start your first project
      </h1>
      <p className="empty-state-body">
        Create a project folder structure from the studio template.
      </p>
      <button
        type="button"
        className="btn btn-primary btn-main"
        onClick={onNewProject}
      >
        New project
      </button>
    </div>
  );
}
