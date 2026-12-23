import { useState } from "react";
import { AlertTriangle, Check } from "lucide-react";
import {
  CommandError,
  CreateProjectResult,
  fileManagerLabel,
  isCommandError,
  revealInFinder,
} from "../lib/api";

interface ProjectCreatedProps {
  result: CreateProjectResult;
  onDone: () => void;
}

export function ProjectCreated({ result, onDone }: ProjectCreatedProps) {
  const [bannerError, setBannerError] = useState<CommandError | null>(null);

  async function handleOpen() {
    setBannerError(null);
    try {
      await revealInFinder(result.projectPath);
    } catch (err) {
      setBannerError(
        isCommandError(err)
          ? err
          : {
              message: "Couldn't open folder.",
              path: result.projectPath,
              fieldErrors: [],
            },
      );
    }
  }

  return (
    <div className="success-screen">
      <div className="success-card">
        {bannerError && (
          <div
            className="error-banner"
            role="alert"
            style={{ width: "100%", textAlign: "left" }}
          >
            <AlertTriangle size={15} className="error-banner-icon" />
            <div className="error-banner-content">
              <div>{bannerError.message}</div>
              {bannerError.path && (
                <div className="error-banner-path">{bannerError.path}</div>
              )}
            </div>
          </div>
        )}

        <div className="success-circle">
          <Check size={22} />
        </div>

        <h1 className="screen-title" style={{ marginBottom: 0 }}>
          Project created
        </h1>
        <p className="success-subtitle">
          {result.counts.verified} folders created and checked
        </p>

        <div className="success-actions">
          <button
            type="button"
            className="btn btn-primary"
            onClick={handleOpen}
          >
            {fileManagerLabel()}
          </button>
          <button
            type="button"
            className="btn btn-secondary"
            onClick={onDone}
          >
            Done
          </button>
        </div>
      </div>
    </div>
  );
}
