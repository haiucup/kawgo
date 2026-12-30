import { useState, type FormEvent } from "react";
import { open as pickPath } from "@tauri-apps/plugin-dialog";
import { FolderOpen, Plus } from "lucide-react";

import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { errorMessage } from "@/lib/api";
import { useAppStore } from "@/lib/app-store";

type Mode = "new" | "clone";

export function AddProjectDialog({ disabled }: { disabled?: boolean }) {
  const [open, setOpen] = useState(false);
  const [busy, setBusy] = useState(false);

  return (
    <Dialog open={open} onOpenChange={(next) => !busy && setOpen(next)}>
      <DialogTrigger asChild>
        <Button size="sm" disabled={disabled}>
          <Plus /> Tambah project
        </Button>
      </DialogTrigger>
      <DialogContent className="sm:max-w-md" showCloseButton={!busy}>
        <DialogHeader>
          <DialogTitle>Tambah project</DialogTitle>
          <DialogDescription>
            Context disimpan di luar repo kode. Repo kode tidak diubah.
          </DialogDescription>
        </DialogHeader>
        <ProjectForm busy={busy} setBusy={setBusy} onDone={() => setOpen(false)} />
      </DialogContent>
    </Dialog>
  );
}

type FormProps = { busy: boolean; setBusy: (busy: boolean) => void; onDone: () => void };

function ProjectForm({ busy, setBusy, onDone }: FormProps) {
  const addProject = useAppStore((s) => s.addProject);
  const [mode, setMode] = useState<Mode>("new");
  const [codePath, setCodePath] = useState("");
  const [name, setName] = useState("");
  const [contextUrl, setContextUrl] = useState("");
  const [error, setError] = useState<string | null>(null);

  async function chooseFolder() {
    try {
      const path = await pickPath({ directory: true, title: "Pilih folder repo kode" });
      if (path) setCodePath(path);
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function submit(e: FormEvent) {
    e.preventDefault();
    setBusy(true);
    setError(null);
    try {
      await addProject(mode === "new" ? { codePath, name } : { codePath, contextUrl });
      onDone();
    } catch (err) {
      setError(errorMessage(err));
    } finally {
      setBusy(false);
    }
  }

  return (
    <form onSubmit={submit} className="grid gap-4">
      <div className="grid gap-2">
        <Label htmlFor="code-path">Folder repo kode</Label>
        <div className="flex gap-2">
          <Input
            id="code-path"
            value={codePath}
            onChange={(e) => setCodePath(e.target.value)}
            required
          />
          <Button type="button" variant="outline" onClick={chooseFolder}>
            <FolderOpen /> Pilih
          </Button>
        </div>
      </div>

      <fieldset className="grid gap-2">
        <legend className="mb-2 text-sm font-medium">Context</legend>
        <ModeOption mode="new" current={mode} onSelect={setMode} label="Buat context baru" />
        <ModeOption
          mode="clone"
          current={mode}
          onSelect={setMode}
          label="Clone repo context yang sudah ada"
        />
      </fieldset>

      {mode === "new" ? (
        <div className="grid gap-2">
          <Label htmlFor="name">Nama project (opsional)</Label>
          <Input
            id="name"
            value={name}
            onChange={(e) => setName(e.target.value)}
            placeholder="Bawaan: nama folder"
          />
        </div>
      ) : (
        <div className="grid gap-2">
          <Label htmlFor="context-url">URL repo context</Label>
          <Input
            id="context-url"
            value={contextUrl}
            onChange={(e) => setContextUrl(e.target.value)}
            placeholder="git@github.com:user/project-context.git"
            required
          />
        </div>
      )}

      {error && (
        <p role="alert" className="text-sm break-words text-destructive">
          {error}
        </p>
      )}
      <Button type="submit" disabled={busy}>
        {busy ? "Memproses…" : "Tambah project"}
      </Button>
    </form>
  );
}

type ModeOptionProps = {
  mode: Mode;
  current: Mode;
  onSelect: (mode: Mode) => void;
  label: string;
};

function ModeOption({ mode, current, onSelect, label }: ModeOptionProps) {
  return (
    <label className="flex items-center gap-2 text-sm">
      <input
        type="radio"
        name="mode"
        className="accent-primary"
        checked={current === mode}
        onChange={() => onSelect(mode)}
      />
      {label}
    </label>
  );
}
