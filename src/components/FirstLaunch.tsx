import { FormEvent, useState } from "react";
import { AlertTriangle, Folder, FolderPlus } from "lucide-react";
import { open } from "@tauri-apps/plugin-dialog";
import { CommandError, isCommandError, Profile, saveProfile } from "../lib/api";
import { validateFolderSegment } from "../lib/validation";

interface FirstLaunchProps {
  onComplete: (profile: Profile) => void | Promise<void>;
}

function middleTruncate(text: string, maxLen = 44): string {
  if (text.length <= maxLen) return text;
  const keepStart = Math.ceil((maxLen - 3) * 0.45);
  const keepEnd = maxLen - 3 - keepStart;
  return `${text.slice(0, keepStart)}...${text.slice(text.length - keepEnd)}`;
}

export function FirstLaunch({ onComplete }: FirstLaunchProps) {
  const [mode, setMode] = useState<"existing" | "create">("existing");
  const [selectedFolder, setSelectedFolder] = useState("");
  const [newFolderName, setNewFolderName] = useState("");
  const [pickerError, setPickerError] = useState<string | null>(null);
  const [nameError, setNameError] = useState<string | null>(null);
  const [bannerError, setBannerError] = useState<CommandError | null>(null);
  const [submitting, setSubmitting] = useState(false);

  const previewPath = (() => {
    const base = selectedFolder.trim();
    if (!base) return "";
    if (mode === "existing") return base;
    const cleanNew = newFolderName.trim();
    if (!cleanNew) return base;
    const sep = base.includes("\\") ? "\\" : "/";
    return `${base.replace(/[/\\]+$/, "")}${sep}${cleanNew}`;
  })();

  async function handleChooseFolder() {
    setBannerError(null);
    setPickerError(null);
    try {
      const selected = await open({
        directory: true,
        multiple: false,
        title:
          mode === "existing"
            ? "Select your Named Folder"
            : "Select where to create your new Named Folder",
      });
      if (typeof selected === "string" && selected.length > 0) {
        setSelectedFolder(selected);
      }
    } catch (err) {
      setBannerError({
        message: isCommandError(err) ? err.message : "Couldn't open folder picker.",
        path: null,
        fieldErrors: [],
      });
    }
  }

  async function handleSubmit(e: FormEvent) {
    e.preventDefault();
    setBannerError(null);
    setPickerError(null);
    setNameError(null);

    if (!selectedFolder.trim()) {
      setPickerError(
        mode === "existing"
          ? "Select a folder first."
          : "Choose a parent location first.",
      );
      return;
    }

    let targetPath = selectedFolder.trim();
    let displayName = "";
    if (mode === "create") {
      const segErr = validateFolderSegment(newFolderName);
      if (segErr) {
        setNameError(segErr);
        return;
      }
      const cleanNew = newFolderName.trim();
      const sep = targetPath.includes("\\") ? "\\" : "/";
      targetPath = `${targetPath.replace(/[/\\]+$/, "")}${sep}${cleanNew}`;
      displayName = cleanNew;
    }

    if (submitting) return;
    setSubmitting(true);
    try {
      const profile = await saveProfile(
        displayName,
        targetPath,
        true,
        mode === "create",
      );
      await onComplete(profile);
    } catch (err) {
      if (isCommandError(err)) {
        setBannerError(err);
      } else {
        setBannerError({
          message: "Couldn't finish setup. Check folder permissions and try again.",
          path: targetPath,
          fieldErrors: [],
        });
      }
    } finally {
      setSubmitting(false);
    }
  }

  return (
    <main className="centered-screen">
      <div className="main-drag-strip" data-tauri-drag-region />

      <div className="card">
        <div className="first-launch-header">
          <div className="first-launch-icon">
            <img src="/logo.png" alt="Shilp Setup logo" className="first-launch-logo" />
          </div>
          <h1 className="first-launch-title">Welcome to Shilp Setup</h1>
          <p className="first-launch-subtitle">
            Select an existing Named Folder or create a new one for your projects
          </p>
        </div>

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

        <form className="first-launch-form" onSubmit={handleSubmit} noValidate>
          <div className="first-launch-mode-tabs">
            <button
              type="button"
              className={`btn ${mode === "existing" ? "btn-primary" : "btn-secondary"}`}
              onClick={() => {
                setMode("existing");
                setPickerError(null);
                setNameError(null);
              }}
            >
              <Folder size={14} />
              Select Folder
            </button>
            <button
              type="button"
              className={`btn ${mode === "create" ? "btn-primary" : "btn-secondary"}`}
              onClick={() => {
                setMode("create");
                setPickerError(null);
                setNameError(null);
              }}
            >
              <FolderPlus size={14} />
              Create New
            </button>
          </div>

          <button
            type="button"
            className="btn btn-secondary btn-full"
            onClick={handleChooseFolder}
          >
            <Folder size={14} />
            {mode === "existing" ? "Choose Named Folder" : "Choose Location"}
          </button>

          {pickerError && <span className="field-error">{pickerError}</span>}

          {mode === "create" && (
            <div className="field-group field-group-tight">
              <label htmlFor="new-named-folder" className="field-label">
                New folder name
              </label>
              <input
                id="new-named-folder"
                type="text"
                autoFocus
                autoComplete="off"
                autoCorrect="off"
                autoCapitalize="off"
                spellCheck={false}
                className={`text-input${nameError ? " has-error" : ""}`}
                placeholder="e.g. Studio Projects"
                value={newFolderName}
                onChange={(e) => {
                  setNewFolderName(e.target.value);
                  setNameError(null);
                }}
              />
              {nameError && <span className="field-error">{nameError}</span>}
            </div>
          )}

          {previewPath && (
            <div className="path-box" title={previewPath}>
              {middleTruncate(previewPath)}
            </div>
          )}

          <button
            type="submit"
            className="btn btn-primary btn-full btn-first-launch-action"
            disabled={submitting}
          >
            {submitting ? "Setting up..." : "Get started"}
          </button>
        </form>
      </div>
    </main>
  );
}
