import { FormEvent, useRef, useState } from "react";
import { AlertTriangle, Folder } from "lucide-react";
import { open } from "@tauri-apps/plugin-dialog";
import { CommandError, isCommandError, Profile, saveProfile } from "../lib/api";
import { validateUserName } from "../lib/validation";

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
  const [step, setStep] = useState<1 | 2>(1);
  const [userName, setUserName] = useState("");
  const [nameTouched, setNameTouched] = useState(false);
  const [nameError, setNameError] = useState<string | null>(null);

  const [rootFolder, setRootFolder] = useState("");
  const [folderError, setFolderError] = useState<string | null>(null);
  const [bannerError, setBannerError] = useState<CommandError | null>(null);
  const [submitting, setSubmitting] = useState(false);

  const nameInputRef = useRef<HTMLInputElement>(null);
  const getStartedBtnRef = useRef<HTMLButtonElement>(null);

  function handleNameBlur() {
    setNameTouched(true);
    setNameError(validateUserName(userName));
  }

  async function handleChooseFolder() {
    setBannerError(null);
    setFolderError(null);
    try {
      const selected = await open({
        directory: true,
        multiple: false,
        title: "Choose where to keep your projects",
      });
      if (typeof selected === "string" && selected.length > 0) {
        setRootFolder(selected);
        requestAnimationFrame(() => {
          getStartedBtnRef.current?.focus();
        });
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

    if (step === 1) {
      const err = validateUserName(userName);
      setNameTouched(true);
      setNameError(err);
      if (err) {
        nameInputRef.current?.focus();
        return;
      }
      setStep(2);
      return;
    }

    if (!rootFolder.trim()) {
      setFolderError("Choose a root folder.");
      return;
    }

    if (submitting) return;
    setSubmitting(true);
    try {
      const profile = await saveProfile(userName, rootFolder);
      await onComplete(profile);
    } catch (err) {
      if (isCommandError(err)) {
        setBannerError(err);
      } else {
        setBannerError({
          message: "Couldn't finish setup. Check folder permissions and try again.",
          path: rootFolder,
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
            {step === 1
              ? "Set up your local workspace profile"
              : "Choose where to keep your projects"}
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

        <form onSubmit={handleSubmit} noValidate>
          {step === 1 ? (
            <>
              <div className="field-group field-group-tight">
                <label className="field-label" htmlFor="user-name-input">
                  Your name
                </label>
                <input
                  ref={nameInputRef}
                  id="user-name-input"
                  className={`text-input${nameError ? " has-error" : ""}`}
                  type="text"
                  value={userName}
                  placeholder="e.g. Rahul Sharma"
                  autoFocus
                  autoComplete="off"
                  autoCorrect="off"
                  autoCapitalize="off"
                  spellCheck={false}
                  onChange={(e) => {
                    const next = e.target.value;
                    setUserName(next);
                    if (nameTouched) {
                      setNameError(validateUserName(next));
                    }
                  }}
                  onBlur={handleNameBlur}
                />
                {nameError && <span className="field-error">{nameError}</span>}
              </div>
              <div className="first-launch-actions">
                <button type="submit" className="btn btn-primary btn-lg">
                  Continue
                </button>
              </div>
            </>
          ) : (
            <>
              <div className="field-group field-group-tight" style={{ gap: 12 }}>
                <button
                  type="button"
                  className="btn btn-secondary btn-lg"
                  style={{ width: "100%" }}
                  onClick={handleChooseFolder}
                >
                  <Folder size={14} />
                  Choose folder
                </button>
                {rootFolder && (
                  <p className="path-preview" title={rootFolder}>
                    {middleTruncate(rootFolder)}
                  </p>
                )}
                {folderError && <span className="field-error">{folderError}</span>}
              </div>
              <div className="first-launch-actions">
                <button
                  ref={getStartedBtnRef}
                  type="submit"
                  className="btn btn-primary btn-lg"
                >
                  Get started
                </button>
              </div>
            </>
          )}
        </form>
      </div>

      <div className="step-dots" aria-hidden="true">
        <span className={`step-dot${step === 1 ? " is-active" : ""}`} />
        <span className={`step-dot${step === 2 ? " is-active" : ""}`} />
      </div>
    </main>
  );
}
