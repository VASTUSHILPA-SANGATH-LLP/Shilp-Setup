import { useState } from "react";
import {
  AlertCircle,
  AlertTriangle,
  ChevronDown,
  ChevronRight,
  Plus,
  RefreshCw,
  Settings,
} from "lucide-react";
import { ProjectRecord } from "../lib/api";

interface SidebarProps {
  projects: ProjectRecord[];
  selectedProjectUuid: string | null;
  isNewProjectOpen: boolean;
  onSelectProject: (uuid: string) => void;
  onOpenNewProject: () => void;
  onOpenSettings: () => void;
  onRefresh: () => void;
}

export function Sidebar({
  projects,
  selectedProjectUuid,
  isNewProjectOpen,
  onSelectProject,
  onOpenNewProject,
  onOpenSettings,
  onRefresh,
}: SidebarProps) {
  const [expanded, setExpanded] = useState<Record<string, boolean>>({});

  function toggleExpand(uuid: string) {
    setExpanded((prev) => ({ ...prev, [uuid]: !prev[uuid] }));
  }

  return (
    <aside className="sidebar">
      <div className="sidebar-drag-space" data-tauri-drag-region />
      <div className="sidebar-header-row">
        <div className="sidebar-label">Projects</div>
        <div className="sidebar-header-actions">
          <button
            type="button"
            className="sidebar-refresh-btn"
            aria-label="Workspace settings"
            title="Settings (Named Folder & Template)"
            onClick={onOpenSettings}
          >
            <Settings size={13} />
          </button>
          <button
            type="button"
            className="sidebar-refresh-btn"
            aria-label="Sync folders"
            title="Sync folders"
            onClick={onRefresh}
          >
            <RefreshCw size={13} />
          </button>
        </div>
      </div>

      <div className="sidebar-list">
        {projects.length === 0 ? (
          <div className="sidebar-empty">No projects yet</div>
        ) : (
          projects.map((project) => {
            const isSelected =
              !isNewProjectOpen && selectedProjectUuid === project.uuid;
            const isExpanded = Boolean(expanded[project.uuid]);

            return (
              <div key={project.uuid} className="sidebar-project-group">
                <div
                  role="button"
                  tabIndex={0}
                  className={`sidebar-project-row${
                    isSelected ? " is-selected" : ""
                  }`}
                  onClick={() => onSelectProject(project.uuid)}
                  onKeyDown={(e) => {
                    if (e.key === "Enter" || e.key === " ") {
                      e.preventDefault();
                      onSelectProject(project.uuid);
                    }
                  }}
                >
                  <button
                    type="button"
                    className="sidebar-chevron-btn"
                    aria-label={
                      isExpanded ? "Collapse project" : "Expand project"
                    }
                    onClick={(e) => {
                      e.stopPropagation();
                      toggleExpand(project.uuid);
                    }}
                  >
                    {isExpanded ? (
                      <ChevronDown size={12} />
                    ) : (
                      <ChevronRight size={12} />
                    )}
                  </button>

                  <div className="sidebar-project-text">
                    <span className="sidebar-project-name-row">
                      <span
                        className="sidebar-project-name"
                        title={project.name}
                      >
                        {project.name}
                      </span>
                      {project.missing ? (
                        <AlertCircle
                          size={12}
                          className="sidebar-missing-icon"
                          aria-label="Can't find folder"
                        />
                      ) : project.namingWarning ? (
                        <AlertTriangle
                          size={12}
                          className="sidebar-warn-icon"
                          aria-label={project.namingWarning}
                        />
                      ) : null}
                    </span>
                    <span
                      className={`sidebar-project-folder${
                        project.missing ? " is-missing" : ""
                      }`}
                      title={
                        project.missing
                          ? "Can't find folder"
                          : project.folderName
                      }
                    >
                      {project.missing
                        ? "Can't find folder"
                        : project.folderName}
                    </span>
                  </div>
                </div>

                {isExpanded && project.subProjects.length > 0 && (
                  <div className="sidebar-subprojects">
                    {project.subProjects.map((sp) => (
                      <div
                        key={sp.folderName}
                        className={`sidebar-subproject-item${
                          sp.missing ? " is-missing" : ""
                        }`}
                        title={
                          sp.missing
                            ? `${sp.subId ? `${sp.subId} ` : ""}${sp.name} (Can't find folder)`
                            : `${sp.subId ? `${sp.subId} ` : ""}${sp.name}`
                        }
                      >
                        {sp.subId ? `${sp.subId} ` : ""}{sp.name}
                      </div>
                    ))}
                  </div>
                )}
              </div>
            );
          })
        )}
      </div>

      <div className="sidebar-footer">
        <button
          type="button"
          className={`sidebar-new-btn${isNewProjectOpen ? " is-selected" : ""}`}
          onClick={onOpenNewProject}
        >
          <Plus size={14} />
          <span>New project</span>
        </button>
      </div>
    </aside>
  );
}
