import { invoke } from "@tauri-apps/api/core";

export interface FieldError {
  field: string;
  message: string;
}

export interface CommandError {
  message: string;
  path: string | null;
  fieldErrors: FieldError[];
}

export interface Profile {
  userName: string;
  rootFolder: string;
  createdAt: string;
  directRoot?: boolean;
}

export interface SubProjectRecord {
  subId: string;
  name: string;
  folderName: string;
  createdAt: string;
  origin?: string;
  lastSeenAt?: string | null;
  missing?: boolean;
  namingWarning?: string | null;
}

export interface ProjectRecord {
  uuid: string;
  projectId: string;
  name: string;
  abv: string;
  folderName: string;
  createdAt: string;
  origin?: string;
  lastSeenAt?: string | null;
  missing?: boolean;
  namingWarning?: string | null;
  subProjects: SubProjectRecord[];
}

export interface TemplateNode {
  name: string;
  children: TemplateNode[];
}

export interface AppState {
  profile: Profile | null;
  projects: ProjectRecord[];
  projectsRoot: string | null;
  rootUnavailable?: boolean;
  syncWarning?: string | null;
}

export interface SubProjectInput {
  subId: string;
  name: string;
}

export interface CreateProjectInput {
  projectId: string;
  name: string;
  abv: string;
  subProjects: SubProjectInput[];
}

export interface PreviewNode {
  name: string;
  isPlaceholder: boolean;
  children: PreviewNode[];
}

export interface PreviewTree {
  root: PreviewNode;
  totalFolders: number;
}

export interface CreationCounts {
  expected: number;
  verified: number;
}

export interface CreateProjectResult {
  project: ProjectRecord;
  counts: CreationCounts;
  projectPath: string;
}

export interface AddSubprojectResult {
  project: ProjectRecord;
  added: SubProjectRecord;
  counts: CreationCounts;
}

export interface SubProjectStatus {
  subId: string;
  name: string;
  folderName: string;
  expected: number;
  existing: number;
  extra: number;
  missing: boolean;
}

export interface ProjectStatus {
  projectUuid: string;
  projectPath: string;
  projectMissing: boolean;
  totalExpected: number;
  totalExisting: number;
  totalExtra: number;
  extraFolders: string[];
  subProjects: SubProjectStatus[];
}

export function isCommandError(err: unknown): err is CommandError {
  return (
    typeof err === "object" &&
    err !== null &&
    "message" in err &&
    typeof (err as CommandError).message === "string"
  );
}

export function getState(): Promise<AppState> {
  return invoke<AppState>("get_state");
}

export function syncProjects(): Promise<AppState> {
  return invoke<AppState>("sync_projects");
}

export function saveProfile(
  userName: string,
  rootFolder: string,
  directRoot = true,
  createFolder = false,
): Promise<Profile> {
  return invoke<Profile>("save_profile", {
    userName,
    rootFolder,
    directRoot,
    createFolder,
  });
}

export function recreateProjectsRoot(): Promise<AppState> {
  return invoke<AppState>("recreate_projects_root");
}

export function buildPreview(input: CreateProjectInput): Promise<PreviewTree> {
  return invoke<PreviewTree>("build_preview", { input });
}

export function createProject(input: CreateProjectInput): Promise<CreateProjectResult> {
  return invoke<CreateProjectResult>("create_project", { input });
}

export function addSubproject(
  projectUuid: string,
  subId: string,
  name: string,
): Promise<AddSubprojectResult> {
  return invoke<AddSubprojectResult>("add_subproject", {
    projectUuid,
    subId,
    name,
  });
}

export function renameProject(
  projectUuid: string,
  name: string,
  projectId?: string,
  abv?: string,
): Promise<ProjectRecord> {
  return invoke<ProjectRecord>("rename_project", {
    projectUuid,
    name,
    projectId: projectId ?? null,
    abv: abv ?? null,
  });
}

export function changeProjectId(
  projectUuid: string,
  projectId: string,
): Promise<ProjectRecord> {
  return invoke<ProjectRecord>("change_project_id", { projectUuid, projectId });
}

export function renameSubproject(
  projectUuid: string,
  subFolderName: string,
  name: string,
  subId?: string,
): Promise<ProjectRecord> {
  return invoke<ProjectRecord>("rename_subproject", {
    projectUuid,
    subFolderName,
    name,
    subId: subId ?? null,
  });
}

export function createMissingFolders(projectUuid: string): Promise<ProjectStatus> {
  return invoke<ProjectStatus>("create_missing_folders", { projectUuid });
}

export function projectStatus(projectUuid: string): Promise<ProjectStatus> {
  return invoke<ProjectStatus>("project_status", { projectUuid });
}

export function getProjectTree(projectUuid: string): Promise<PreviewTree> {
  return invoke<PreviewTree>("get_project_tree", { projectUuid });
}

export function removeProject(projectUuid: string): Promise<ProjectRecord[]> {
  return invoke<ProjectRecord[]>("remove_project", { projectUuid });
}

export function deleteProject(projectUuid: string): Promise<ProjectRecord[]> {
  return invoke<ProjectRecord[]>("delete_project", { projectUuid });
}

export function deleteSubproject(
  projectUuid: string,
  subFolderName: string,
): Promise<ProjectRecord> {
  return invoke<ProjectRecord>("delete_subproject", {
    projectUuid,
    subFolderName,
  });
}

export function recreateProjectFolders(projectUuid: string): Promise<ProjectRecord> {
  return invoke<ProjectRecord>("recreate_project_folders", { projectUuid });
}

export function recreateSubprojectFolders(
  projectUuid: string,
  subFolderName: string,
): Promise<ProjectRecord> {
  return invoke<ProjectRecord>("recreate_subproject_folders", {
    projectUuid,
    subFolderName,
  });
}

export function renameTreeFolder(
  projectUuid: string,
  relPath: string,
  newName: string,
): Promise<PreviewTree> {
  return invoke<PreviewTree>("rename_tree_folder", {
    projectUuid,
    relPath,
    newName,
  });
}

export function createTreeFolder(
  projectUuid: string,
  parentRelPath: string,
  folderName: string,
): Promise<PreviewTree> {
  return invoke<PreviewTree>("create_tree_folder", {
    projectUuid,
    parentRelPath,
    folderName,
  });
}

export function deleteTreeFolder(
  projectUuid: string,
  relPath: string,
): Promise<PreviewTree> {
  return invoke<PreviewTree>("delete_tree_folder", {
    projectUuid,
    relPath,
  });
}

export function getTemplateNodes(): Promise<TemplateNode[]> {
  return invoke<TemplateNode[]>("get_template_nodes");
}

export function saveCustomTemplate(nodes: TemplateNode[]): Promise<TemplateNode[]> {
  return invoke<TemplateNode[]>("save_custom_template_cmd", { nodes });
}

export function resetCustomTemplate(): Promise<TemplateNode[]> {
  return invoke<TemplateNode[]>("reset_custom_template_cmd");
}

export function revealInFinder(path: string): Promise<void> {
  return invoke<void>("reveal_in_finder", { path });
}
