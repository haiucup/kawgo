import { create } from "zustand";

import { api, errorMessage, type Dependency, type NewProject, type Project, type StoreInfo } from "@/lib/api";

type AppState = {
  loading: boolean;
  error: string | null;
  notice: string | null;
  store: StoreInfo | null;
  projects: Project[];
  dependencies: Dependency[];
  selectedId: string | null;
  load: () => Promise<void>;
  select: (id: string) => void;
  /** Melempar error supaya formulir bisa menampilkannya di tempat. */
  addProject: (input: NewProject) => Promise<void>;
  relocateStore: (parent: string) => Promise<void>;
};

export const useAppStore = create<AppState>()((set, get) => ({
  loading: true,
  error: null,
  notice: null,
  store: null,
  projects: [],
  dependencies: [],
  selectedId: null,

  load: async () => {
    set({ loading: true, error: null });
    try {
      const dependencies = await api.checkDependencies();
      set({ dependencies });
      const store = await api.initStore();
      const projects = await api.listProjects();
      set({ store, projects, selectedId: get().selectedId ?? projects[0]?.id ?? null });
    } catch (e) {
      set({ error: errorMessage(e) });
    } finally {
      set({ loading: false });
    }
  },

  select: (id) => set({ selectedId: id }),

  addProject: async (input) => {
    const project = await api.addProject(input);
    set({ projects: [...get().projects, project], selectedId: project.id });
  },

  relocateStore: async (parent) => {
    const old = get().store?.path;
    set({ error: null, notice: null });
    try {
      const store = await api.relocateStore(parent);
      set({ store, projects: await api.listProjects() });
      if (old && old !== store.path) {
        set({ notice: `Penyimpanan pindah ke ${store.path}. Salinan lama masih ada di ${old}.` });
      }
    } catch (e) {
      set({ error: errorMessage(e) });
    }
  },
}));
