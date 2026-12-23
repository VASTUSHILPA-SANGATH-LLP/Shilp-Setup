import { useEffect } from "react";
import { FolderCog, LayoutTemplate, X } from "lucide-react";

interface SettingsModalProps {
  namedFolderPath: string | null;
  onChangeNamedFolder: () => void;
  onOpenTemplateModal: () => void;
  onClose: () => void;
}

export function SettingsModal({
  namedFolderPath,
  onChangeNamedFolder,
  onOpenTemplateModal,
  onClose,
}: SettingsModalProps) {
  useEffect(() => {
    function handleKeyDown(e: KeyboardEvent) {
      if (e.key === "Escape") {
        onClose();
      }
    }
    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [onClose]);

  return (
    <div className="dialog-backdrop" onClick={onClose}>
      <div
        className="dialog-card settings-modal-card"
        role="dialog"
        aria-modal="true"
        aria-labelledby="settings-modal-title"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="template-modal-header">
          <div>
            <h2 id="settings-modal-title" className="dialog-title">
              Workspace Settings
            </h2>
            <p className="template-modal-sub">
              Manage your Named Folder and studio folder template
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

        <div className="settings-section">
          <div className="settings-section-label">Named Folder</div>
          <div className="path-box" title={namedFolderPath ?? ""}>
            {namedFolderPath || "Not selected"}
          </div>
          <button
            type="button"
            autoFocus
            className="btn btn-secondary btn-full"
            onClick={() => {
              onClose();
              onChangeNamedFolder();
            }}
          >
            <FolderCog size={14} />
            Change Named Folder
          </button>
        </div>

        <div className="settings-section">
          <div className="settings-section-label">Studio Folder Template</div>
          <p className="settings-section-hint">
            Add, rename, or remove folders created inside every new sub-project.
          </p>
          <button
            type="button"
            className="btn btn-secondary btn-full"
            onClick={() => {
              onClose();
              onOpenTemplateModal();
            }}
          >
            <LayoutTemplate size={14} />
            Customize Template
          </button>
        </div>
      </div>
    </div>
  );
}
