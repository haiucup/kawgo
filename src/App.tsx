import { useEffect } from "react";
import { open as pickPath } from "@tauri-apps/plugin-dialog";
import { TriangleAlert } from "lucide-react";

import { AddProjectDialog } from "@/components/add-project-dialog";
import { DependencyNotice } from "@/components/dependency-notice";
import { Button } from "@/components/ui/button";
import type { Project } from "@/lib/api";
import { useAppStore } from "@/lib/app-store";
import { cn } from "@/lib/utils";

export default function App() {
  const { loading, error, notice, store, projects, dependencies, selectedId, load, select } =
    useAppStore();
  const selected = projects.find((p) => p.id === selectedId);

  useEffect(() => {
    void load();
  }, [load]);

  return (
    <div className="flex h-screen flex-col">
      <DependencyNotice dependencies={dependencies} />
      {error && (
        <div role="alert" className="flex items-center gap-3 border-b px-4 py-3 text-sm text-destructive">
          <span className="min-w-0 flex-1 break-words">{error}</span>
          <Button size="sm" variant="outline" onClick={() => void load()}>
            Coba lagi
          </Button>
        </div>
      )}
      {notice && (
        <p role="status" className="border-b bg-muted px-4 py-3 text-sm break-words">
          {notice}
        </p>
      )}

      <div className="flex min-h-0 flex-1">
        <aside className="flex w-64 shrink-0 flex-col border-r bg-sidebar">
          <div className="flex items-center justify-between p-3">
            <h1 className="text-sm font-semibold">Project</h1>
            <AddProjectDialog disabled={!store} />
          </div>
          <nav className="flex-1 overflow-y-auto px-2" aria-label="Daftar project">
            {projects.map((p) => (
              <button
                key={p.id}
                type="button"
                onClick={() => select(p.id)}
                aria-current={p.id === selectedId}
                className={cn(
                  "flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-left text-sm hover:bg-sidebar-accent",
                  p.id === selectedId && "bg-sidebar-accent font-medium",
                )}
              >
                <span className="truncate">{p.name}</span>
                {p.problem && (
                  <TriangleAlert className="ml-auto size-4 shrink-0 text-destructive" aria-label="Bermasalah" />
                )}
              </button>
            ))}
          </nav>
          {store && <StoreLocation path={store.path} />}
        </aside>

        <main className="min-w-0 flex-1 overflow-y-auto p-6">
          {selected ? (
            <ProjectDetail project={selected} />
          ) : (
            !loading &&
            store && (
              <p className="text-sm text-muted-foreground">
                Belum ada project. Tambahkan folder repo kode untuk mulai.
              </p>
            )
          )}
        </main>
      </div>
    </div>
  );
}

function StoreLocation({ path }: { path: string }) {
  const relocate = useAppStore((s) => s.relocateStore);

  async function change() {
    const parent = await pickPath({ directory: true, title: "Pilih lokasi penyimpanan baru" });
    if (parent) await relocate(parent);
  }

  return (
    <div className="grid gap-2 border-t p-3 text-xs">
      <span className="text-muted-foreground">Penyimpanan</span>
      <span className="break-all select-text">{path}</span>
      <Button size="sm" variant="outline" onClick={() => void change()}>
        Ganti lokasi
      </Button>
    </div>
  );
}

function ProjectDetail({ project }: { project: Project }) {
  const rows = [
    ["Repo kode", project.codePath],
    ["Remote kode", project.codeRemote ?? "Tidak ada remote"],
    ["Folder context", project.contextPath],
  ];
  return (
    <article className="grid gap-6">
      <h2 className="text-xl font-semibold">{project.name}</h2>
      {project.problem && (
        <p role="alert" className="text-sm break-words text-destructive">
          {project.problem}
        </p>
      )}
      <dl className="grid gap-4 text-sm">
        {rows.map(([label, value]) => (
          <div key={label} className="grid gap-1">
            <dt className="text-muted-foreground">{label}</dt>
            <dd className="font-mono text-xs break-all select-text">{value}</dd>
          </div>
        ))}
      </dl>
    </article>
  );
}
