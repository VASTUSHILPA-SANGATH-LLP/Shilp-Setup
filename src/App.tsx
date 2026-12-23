import { useCallback, useEffect, useState } from "react";
import { AlertTriangle, X } from "lucide-react";
import { listen } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import "./App.css";
import { EmptyState } from "./components/EmptyState";
import { FirstLaunch } from "./components/FirstLaunch";
import { NewProject } from "./components/NewProject";
import { ProjectCreated } from "./components/ProjectCreated";
import { ProjectDetail } from "./components/ProjectDetail";
import { Sidebar } from "./components/Sidebar";
import { SettingsModal } from "./components/SettingsModal";
import { TemplateModal } from "./components/TemplateModal";
import {
  AppState,
  CommandError,
  CreateProjectResult,
  getState,
  isCommandError,
  isMacPlatform,
  recreateProjectsRoot,
  saveProfile,
} from "./lib/api";

type ViewState =
  | { kind: "empty" }
  | { kind: "new" }
  | { kind: "created"; result: CreateProjectResult }
  | { kind: "detail"; projectUuid: string };

function App() {
  const [appState, setAppState] = useState<AppState | null>(null);
  const [loadError, setLoadError] = useState<CommandError | null>(null);
  const [actionError, setActionError] = useState<CommandError | null>(null);
  const [view, setView] = useState<ViewState>({ kind: "empty" });
  const [lastProjectUuid, setLastProjectUuid] = useState<string | null>(null);
  const [syncTick, setSyncTick] = useState(0);
  const [syncing, setSyncing] = useState(false);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [templateModalOpen, setTemplateModalOpen] = useState(false);

  const refreshState = useCallback(
    async (initial = false): Promise<AppState | null> => {
      setSyncing(true);
      try {
        const next = await getState();
        setAppState(next);
        setLoadError(null);
        setSyncTick((prev) => prev + 1);
        if (initial) {
          if (next.projects.length > 0) {
            setView({ kind: "detail", projectUuid: next.projects[0].uuid });
          } else {
            setView({ kind: "empty" });
          }
        }
        return next;
      } catch (err) {
        if (isCommandError(err)) {
          setLoadError(err);
        } else {
          setLoadError({
            message: "Couldn't read saved application data.",
            path: null,
            fieldErrors: [],
          });
        }
        return null;
      } finally {
        setSyncing(false);
      }
    },
    [],
  );

  useEffect(() => {
    if (isMacPlatform()) {
      document.documentElement.dataset.platform = "macos";
    }
    void refreshState(true);
  }, [refreshState]);

  const profileReady = Boolean(appState?.profile);

  useEffect(() => {
    if (!profileReady) return;
    const handleFocus = () => {
      void refreshState(false);
    };
    window.addEventListener("focus", handleFocus);

    let disposed = false;
    let unlisten: (() => void) | null = null;
    if (typeof window !== "undefined" && "__TAURI_INTERNALS__" in window) {
      void listen("projects-synced", () => {
        void refreshState(false);
      }).then((fn) => {
        if (disposed) {
          fn();
        } else {
          unlisten = fn;
        }
      });
    }

    return () => {
      disposed = true;
      window.removeEventListener("focus", handleFocus);
      if (unlisten) unlisten();
    };
  }, [profileReady, refreshState]);

  useEffect(() => {
    if (!profileReady) return;
    function handleShortcut(e: KeyboardEvent) {
      if (settingsOpen || templateModalOpen || document.querySelector('[role="dialog"]')) {
        return;
      }
      if ((e.metaKey || e.ctrlKey) && !e.shiftKey && !e.altKey && e.key.toLowerCase() === "n") {
        e.preventDefault();
        setView({ kind: "new" });
      }
    }
    window.addEventListener("keydown", handleShortcut);
    return () => window.removeEventListener("keydown", handleShortcut);
  }, [profileReady, settingsOpen, templateModalOpen]);

  if (loadError) {
    return (
      <main className="centered-screen">
        <div className="main-drag-strip" data-tauri-drag-region />
        <div className="card">
          <div className="error-banner" role="alert">
            <AlertTriangle size={15} className="error-banner-icon" />
            <div className="error-banner-content">
              <div>{loadError.message}</div>
              {loadError.path && (
                <div className="error-banner-path">{loadError.path}</div>
              )}
            </div>
          </div>
          <button
            type="button"
            className="btn btn-primary btn-full"
            onClick={() => void refreshState(true)}
          >
            Retry
          </button>
        </div>
      </main>
    );
  }

  if (!appState) {
    return (
      <main className="app-shell app-shell-loading">
        <span className="sidebar-empty">Loading workspace...</span>
      </main>
    );
  }

  if (!appState.profile) {
    return (
      <FirstLaunch
        onComplete={async () => {
          await refreshState(true);
        }}
      />
    );
  }

  const existingFolders = appState.projects.map((p) => p.folderName);
  const selectedProjectUuid =
    view.kind === "detail" ? view.projectUuid : null;
  const selectedProject =
    selectedProjectUuid !== null
      ? appState.projects.find((p) => p.uuid === selectedProjectUuid) ?? null
      : null;

  async function handleChangeNamedFolder() {
    setActionError(null);
    try {
      const selected = await open({
        directory: true,
        multiple: false,
        title: "Select Named Folder for your projects",
      });
      if (typeof selected === "string" && selected.length > 0) {
        await saveProfile("", selected, true, false);
        await refreshState(true);
      }
    } catch (err) {
      setActionError(
        isCommandError(err)
          ? err
          : {
              message: "Couldn't switch Named Folder. Check folder permissions.",
              path: null,
              fieldErrors: [],
            },
      );
    }
  }

  async function handleRecreateNamedFolder() {
    setActionError(null);
    try {
      await recreateProjectsRoot();
      await refreshState(true);
    } catch (err) {
      setActionError(
        isCommandError(err)
          ? err
          : {
              message: "Couldn't create Named Folder. Check parent folder permissions.",
              path: null,
              fieldErrors: [],
            },
      );
    }
  }

  return (
    <div className="main-layout">
      <Sidebar
        projects={appState.projects}
        selectedProjectUuid={selectedProjectUuid}
        isNewProjectOpen={view.kind === "new"}
        syncing={syncing}
        onSelectProject={(uuid) => {
          setLastProjectUuid(uuid);
          setView({ kind: "detail", projectUuid: uuid });
        }}
        onOpenNewProject={() => {
          if (view.kind === "detail") {
            setLastProjectUuid(view.projectUuid);
          }
          setView({ kind: "new" });
        }}
        onOpenSettings={() => setSettingsOpen(true)}
        onRefresh={() => {
          void refreshState(false);
        }}
      />

      <main className="main-area">
        <div className="main-drag-strip" data-tauri-drag-region />
        {actionError && (
          <div className="sync-warning-strip" role="alert">
            <AlertTriangle size={14} className="error-banner-icon" />
            <span className="sync-warning-text">
              {actionError.message}
              {actionError.path ? ` (${actionError.path})` : ""}
            </span>
            <button
              type="button"
              className="btn-row-rename"
              aria-label="Dismiss error"
              onClick={() => setActionError(null)}
            >
              <X size={13} />
            </button>
          </div>
        )}
        {appState.syncWarning && (
          <div className="sync-warning-strip" role="status">
            <AlertTriangle size={14} className="error-banner-icon" />
            <span className="sync-warning-text">{appState.syncWarning}</span>
            {appState.rootUnavailable && (
              <div className="sync-warning-actions">
                <button
                  type="button"
                  className="btn btn-secondary sync-warning-btn"
                  onClick={() => void handleChangeNamedFolder()}
                >
                  Select folder
                </button>
                <button
                  type="button"
                  className="btn btn-primary sync-warning-btn"
                  onClick={() => void handleRecreateNamedFolder()}
                >
                  Create folder
                </button>
              </div>
            )}
          </div>
        )}
        {view.kind === "new" ? (
          <NewProject
            existingProjectFolders={existingFolders}
            syncTick={syncTick}
            onCreated={async (result) => {
              await refreshState(false);
              setView({ kind: "created", result });
            }}
            onCancel={() => {
              const target =
                (lastProjectUuid &&
                appState.projects.some((p) => p.uuid === lastProjectUuid)
                  ? lastProjectUuid
                  : appState.projects[0]?.uuid) ?? null;
              if (target) {
                setView({ kind: "detail", projectUuid: target });
              } else {
                setView({ kind: "empty" });
              }
            }}
          />
        ) : view.kind === "created" ? (
          <ProjectCreated
            result={view.result}
            onDone={async () => {
              const uuid = view.result.project.uuid;
              await refreshState(false);
              setView({ kind: "detail", projectUuid: uuid });
            }}
          />
        ) : view.kind === "detail" && selectedProject ? (
          <ProjectDetail
            project={selectedProject}
            projectsRoot={appState.projectsRoot}
            syncTick={syncTick}
            onUpdated={async () => {
              await refreshState(false);
            }}
            onRemoved={async () => {
              const next = await refreshState(false);
              if (next && next.projects.length > 0) {
                setView({ kind: "detail", projectUuid: next.projects[0].uuid });
              } else {
                setView({ kind: "empty" });
              }
            }}
          />
        ) : (
          <EmptyState onNewProject={() => setView({ kind: "new" })} />
        )}
      </main>

      {settingsOpen && (
        <SettingsModal
          namedFolderPath={appState.projectsRoot}
          onChangeNamedFolder={() => void handleChangeNamedFolder()}
          onOpenTemplateModal={() => setTemplateModalOpen(true)}
          onClose={() => setSettingsOpen(false)}
        />
      )}

      {templateModalOpen && (
        <TemplateModal
          onClose={() => setTemplateModalOpen(false)}
          onSaved={() => {
            void refreshState(false);
          }}
        />
      )}
    </div>
  );
}

export default App;
