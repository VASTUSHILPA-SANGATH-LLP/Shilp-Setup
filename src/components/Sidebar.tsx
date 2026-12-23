import { useMemo, useState } from "react";
import {
  AlertCircle,
  AlertTriangle,
  ChevronDown,
  ChevronRight,
  Plus,
  RefreshCw,
  Search,
  Settings,
} from "lucide-react";
import { ProjectRecord } from "../lib/api";

interface SidebarProps {
  projects: ProjectRecord[];
  selectedProjectUuid: string | null;
  isNewProjectOpen: boolean;
  syncing?: boolean;
  onSelectProject: (uuid: string) => void;
  onOpenNewProject: () => void;
  onOpenSettings: () => void;
  onRefresh: () => void;
}

export function Sidebar({
  projects,
  selectedProjectUuid,
  isNewProjectOpen,
  syncing = false,
  onSelectProject,
  onOpenNewProject,
  onOpenSettings,
  onRefresh,
}: SidebarProps) {
  const [expanded, setExpanded] = useState<Record<string, boolean>>({});
  const [query, setQuery] = useState("");

  function toggleExpand(uuid: string) {
    setExpanded((prev) => ({ ...prev, [uuid]: !prev[uuid] }));
  }

  const filteredProjects = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!q) return projects;
    return projects.filter(
      (p) =>
        p.name.toLowerCase().includes(q) ||
        p.folderName.toLowerCase().includes(q) ||
        p.projectId.toLowerCase().includes(q) ||
        p.abv.toLowerCase().includes(q),
    );
  }, [projects, query]);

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
            disabled={syncing}
            onClick={onRefresh}
          >
            <RefreshCw size={13} className={syncing ? "is-spinning" : ""} />
          </button>
        </div>
      </div>

      {projects.length > 5 && (
        <div className="sidebar-search-wrap">
          <Search size={12} className="sidebar-search-icon" />
          <input
            type="text"
            aria-label="Filter projects"
            autoComplete="off"
            autoCorrect="off"
            autoCapitalize="off"
            spellCheck={false}
            className="text-input sidebar-search-input"
            placeholder="Filter projects..."
            value={query}
            onChange={(e) => setQuery(e.target.value)}
          />
        </div>
      )}

      <div className="sidebar-list">
        {projects.length === 0 ? (
          <div className="sidebar-empty">No projects yet</div>
        ) : filteredProjects.length === 0 ? (
          <div className="sidebar-empty">No matching projects</div>
        ) : (
          filteredProjects.map((project) => {
            const isSelected =
              !isNewProjectOpen && selectedProjectUuid === project.uuid;
            const hasSubs = project.subProjects.length > 0;
            const isExpanded = hasSubs && Boolean(expanded[project.uuid]);

            return (
              <div key={project.uuid} className="sidebar-project-group">
                <div
                  className={`sidebar-project-row${
                    isSelected ? " is-selected" : ""
                  }`}
                >
                  {hasSubs ? (
                    <button
                      type="button"
                      className="sidebar-chevron-btn"
                      aria-label={
                        isExpanded ? "Collapse project" : "Expand project"
                      }
                      aria-expanded={isExpanded}
                      onClick={() => toggleExpand(project.uuid)}
                    >
                      {isExpanded ? (
                        <ChevronDown size={12} />
                      ) : (
                        <ChevronRight size={12} />
                      )}
                    </button>
                  ) : (
                    <span className="sidebar-chevron-spacer" aria-hidden="true" />
                  )}

                  <button
                    type="button"
                    className="sidebar-project-select"
                    onClick={() => onSelectProject(project.uuid)}
                  >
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
                  </button>
                </div>

                {isExpanded && (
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
