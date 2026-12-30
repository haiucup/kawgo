import { invoke } from "@tauri-apps/api/core";

export type StoreInfo = { path: string; isDefault: boolean };

export type Project = {
  id: string;
  name: string;
  codeRemote: string | null;
  codePath: string;
  contextPath: string;
  problem: string | null;
};

export type Dependency = {
  name: string;
  version: string | null;
  required: string | null;
  ok: boolean;
};

export type NewProject = { codePath: string; name?: string; contextUrl?: string };

export const api = {
  initStore: () => invoke<StoreInfo>("init_store"),
  relocateStore: (parent: string) => invoke<StoreInfo>("relocate_store", { parent }),
  listProjects: () => invoke<Project[]>("list_projects"),
  addProject: (input: NewProject) => invoke<Project>("add_project", { input }),
  checkDependencies: () => invoke<Dependency[]>("check_dependencies"),
};

/** Perintah Rust gagal dengan `{ code, message }`; Tauri sendiri memakai string. */
export function errorMessage(e: unknown): string {
  if (typeof e === "object" && e !== null && "message" in e) return String(e.message);
  return String(e);
}
