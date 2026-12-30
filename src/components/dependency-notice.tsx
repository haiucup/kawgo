import type { Dependency } from "@/lib/api";

const INSTALL: Record<string, string> = {
  git: "Pasang git dari https://git-scm.com/downloads.",
  graphify: "Graphify membutuhkan Python 3.10+. Panduan: https://github.com/graphify-labs/graphify.",
};

export function DependencyNotice({ dependencies }: { dependencies: Dependency[] }) {
  const missing = dependencies.filter((d) => !d.ok);
  if (missing.length === 0) return null;
  return (
    <div role="alert" className="border-b bg-muted px-4 py-3 text-sm">
      {missing.map((d) => (
        <p key={d.name} className="select-text">
          <strong>{d.name}</strong>{" "}
          {d.version
            ? `versi ${d.version} terpasang, sedangkan Aplikasi membutuhkan ${d.required}.`
            : "belum terpasang."}{" "}
          {INSTALL[d.name]}
        </p>
      ))}
    </div>
  );
}
