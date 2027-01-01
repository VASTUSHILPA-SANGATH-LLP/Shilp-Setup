import { FormEvent, useState } from "react";
import { AlertTriangle, ArrowLeft, ChevronRight, FolderOpen, FolderPlus } from "lucide-react";
import { open } from "@tauri-apps/plugin-dialog";
import { CommandError, isCommandError, Profile, saveProfile } from "../lib/api";
import { validateFolderSegment } from "../lib/validation";

interface FirstLaunchProps {
  onComplete: (profile: Profile) => void | Promise<void>;
}

type SetupStep = "choose" | "create" | "existing";

function middleTruncate(text: string, maxLen = 46): string {
  if (text.length <= maxLen) return text;
  const keepStart = Math.ceil((maxLen - 3) * 0.45);
  const keepEnd = maxLen - 3 - keepStart;
  return `${text.slice(0, keepStart)}...${text.slice(text.length - keepEnd)}`;
}

export function FirstLaunch({ onComplete }: FirstLaunchProps) {
  const [step, setStep] = useState<SetupStep>("choose");
  const [selectedFolder, setSelectedFolder] = useState("");
  const [newFolderName, setNewFolderName] = useState("");
  const [pickerError, setPickerError] = useState<string | null>(null);
  const [nameError, setNameError] = useState<string | null>(null);
  const [bannerError, setBannerError] = useState<CommandError | null>(null);
  const [submitting, setSubmitting] = useState(false);

  const sep = selectedFolder.includes("\\") ? "\\" : "/";
  const trimmedBase = selectedFolder.trim().replace(/[/\\]+$/, "");
  const cleanNewName = newFolderName.trim();
  const previewPath =
    !trimmedBase
      ? ""
      : step === "existing"
        ? trimmedBase
        : cleanNewName
          ? `${trimmedBase}${sep}${cleanNewName}`
          : trimmedBase;

  function goToStep(next: SetupStep) {
    setStep(next);
    setPickerError(null);
    setNameError(null);
    setBannerError(null);
    setSelectedFolder("");
  }

  async function handleChooseFolder() {
    setBannerError(null);
    setPickerError(null);
    try {
      const selected = await open({
        directory: true,
        multiple: false,
        title:
          step === "existing"
            ? "Choose your projects folder"
            : "Choose where to save your new folder",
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

    if (step === "create") {
      const segErr = validateFolderSegment(newFolderName);
      if (segErr) {
        setNameError(segErr);
        return;
      }
    }

    if (!trimmedBase) {
      setPickerError(
        step === "existing"
          ? "Pick a folder first."
          : "Pick a location to save your folder.",
      );
      return;
    }

    const targetPath =
      step === "create" ? `${trimmedBase}${sep}${cleanNewName}` : trimmedBase;
    const displayName = step === "create" ? cleanNewName : "";

    if (submitting) return;
    setSubmitting(true);
    try {
      const profile = await saveProfile(
        displayName,
        targetPath,
        true,
        step === "create",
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

      <div className="card setup-card">
        {step !== "choose" && (
          <button
            type="button"
            className="setup-back-btn"
            onClick={() => goToStep("choose")}
            disabled={submitting}
          >
            <ArrowLeft size={14} />
            Back
          </button>
        )}

        <div className="first-launch-header">
          <div className="first-launch-icon">
            <img src="/logo.png" alt="Shilp Setup logo" className="first-launch-logo" />
          </div>
          <span className="setup-step-meta">
            {step === "choose" ? "Step 1 of 2" : "Step 2 of 2"}
          </span>
          <h1 className="first-launch-title">
            {step === "choose"
              ? "Welcome to Shilp Setup"
              : step === "create"
                ? "Create your folder"
                : "Open your folder"}
          </h1>
          <p className="first-launch-subtitle">
            {step === "choose"
              ? "Choose how you want to set up your projects folder."
              : step === "create"
                ? "Give your folder a name and pick where to save it."
                : "Select the folder where your projects will be stored."}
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

        {step === "choose" ? (
          <div className="setup-choice-list">
            <button
              type="button"
              className="setup-choice-row"
              onClick={() => goToStep("create")}
            >
              <span className="setup-choice-icon is-accent">
                <FolderPlus size={18} />
              </span>
              <span className="setup-choice-text">
                <span className="setup-choice-title">Create a new folder</span>
                <span className="setup-choice-desc">
                  Start fresh by making a folder for your projects
                </span>
              </span>
              <ChevronRight size={16} className="setup-choice-chevron" />
            </button>

            <button
              type="button"
              className="setup-choice-row"
              onClick={() => goToStep("existing")}
            >
              <span className="setup-choice-icon">
                <FolderOpen size={18} />
              </span>
              <span className="setup-choice-text">
                <span className="setup-choice-title">Use an existing folder</span>
                <span className="setup-choice-desc">
                  Pick a folder you already made on your computer
                </span>
              </span>
              <ChevronRight size={16} className="setup-choice-chevron" />
            </button>
          </div>
        ) : (
          <form className="first-launch-form" onSubmit={handleSubmit} noValidate>
            {step === "create" && (
              <div className="field-group field-group-tight">
                <label htmlFor="new-named-folder" className="field-label">
                  1. Name your folder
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
                  placeholder="e.g. Rahul Projects"
                  value={newFolderName}
                  onChange={(e) => {
                    setNewFolderName(e.target.value);
                    setNameError(null);
                  }}
                />
                {nameError && <span className="field-error">{nameError}</span>}
              </div>
            )}

            <div className="field-group field-group-tight">
              <span className="field-label">
                {step === "create"
                  ? "2. Where should we save it?"
                  : "Pick your folder"}
              </span>
              <button
                type="button"
                className="btn btn-secondary btn-full"
                onClick={handleChooseFolder}
              >
                <FolderOpen size={14} />
                {selectedFolder
                  ? "Change location"
                  : step === "create"
                    ? "Choose location..."
                    : "Browse folder..."}
              </button>
              {pickerError && <span className="field-error">{pickerError}</span>}
            </div>

            {previewPath && (
              <div className="setup-preview">
                <span className="setup-preview-label">
                  {step === "create" ? "Will create:" : "Selected folder:"}
                </span>
                <div className="path-box" title={previewPath}>
                  {middleTruncate(previewPath)}
                </div>
              </div>
            )}

            <button
              type="submit"
              className="btn btn-primary btn-full btn-first-launch-action"
              disabled={
                submitting ||
                !trimmedBase ||
                (step === "create" && !cleanNewName)
              }
            >
              {submitting
                ? "Setting up..."
                : step === "create"
                  ? "Create folder & start"
                  : "Open folder & start"}
            </button>
          </form>
        )}
      </div>
    </main>
  );
}
