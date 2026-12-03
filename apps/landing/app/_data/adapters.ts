import type { LogoName, TileColors } from "../_components/logo";

type Identity = {
  kind: "Agent" | "Pipelines";
  logo: LogoName | undefined;
  colors: TileColors;
};

export type Adapter = Identity & {
  identifier: string;
  name: string;
  shows: string;
  answers: string;
  state: string;
  guide: string;
};

type Manifest = {
  blossom?: { adapter?: unknown };
};

const neutral: TileColors = { background: "#f2f2f0", foreground: "#000000" };

function agent(logo: LogoName | undefined, colors: TileColors = neutral): Identity {
  return { kind: "Agent", logo, colors };
}

const identities: Readonly<Record<string, Identity>> = {
  claude: agent("claude", { background: "#d97757", foreground: "#ffffff" }),
  codex: agent("codex"),
  gemini: agent("gemini", { background: "#8e75b2", foreground: "#000000" }),
  cursor: agent("cursor"),
  copilot: agent("copilot"),
  antigravity: agent(undefined),
  grok: agent(undefined),
  kiro: agent(undefined),
  kimi: agent("kimi"),
  vibe: agent("mistral", { background: "#fa520f", foreground: "#000000" }),
  qoder: agent(undefined),
  qwen: agent("qwen", { background: "#6950ef", foreground: "#ffffff" }),
  zcode: agent(undefined),
  devin: agent(undefined),
  codebuddy: agent("codebuddy", { background: "#6c4dff", foreground: "#ffffff" }),
  droid: agent(undefined),
  opencode: agent("opencode"),
  codewhale: agent(undefined),
  hermes: agent(undefined),
  trae: agent("trae", { background: "#32f08c", foreground: "#000000" }),
  qoderwork: agent(undefined),
  qwenwork: agent("qwen", { background: "#6950ef", foreground: "#ffffff" }),
  actions: {
    kind: "Pipelines",
    logo: "actions",
    colors: { background: "#2088ff", foreground: "#ffffff" },
  },
};

const readme = Object.values(
  import.meta.glob<string>("../../../../README.md", { eager: true, import: "default" }),
).join("");

const manifests = import.meta.glob<Manifest>("../../../../adapters/*/package.json", {
  eager: true,
  import: "default",
});

const row =
  /^\| \[(?<name>[^\]]+)\]\(adapters\/(?<identifier>[a-z]+)\/README\.md\) \| (?<shows>[^|]+) \| (?<answers>[^|]+) \| (?<state>[^|]+) \|$/gm;

function rowsOfTheReadme(): Adapter[] {
  return [...readme.matchAll(row)].map((match) => {
    const { name = "", identifier = "", shows = "", answers = "", state = "" } = match.groups ?? {};
    const identity = identities[identifier];
    if (identity === undefined) {
      throw new Error(`The README lists ${identifier}, which has no tile in the landing`);
    }
    return {
      ...identity,
      identifier,
      name,
      shows,
      answers,
      state,
      guide: `adapters/${identifier}/README.md`,
    };
  });
}

function includedAdapters(): string[] {
  return Object.entries(manifests)
    .filter(([, manifest]) => manifest.blossom?.adapter !== undefined)
    .map(([path]) => path.split("/").at(-2) ?? path);
}

function checked(rows: Adapter[]): Adapter[] {
  const listed = new Set(rows.map((adapter) => adapter.identifier));
  const included = includedAdapters();
  const unlisted = included.filter((identifier) => !listed.has(identifier));
  const unknown = [...listed].filter((identifier) => !included.includes(identifier));
  const unused = Object.keys(identities).filter((identifier) => !listed.has(identifier));
  const disagreements = [
    { reason: "adapters missing from the table of the README", identifiers: unlisted },
    { reason: "rows of the README without an adapter", identifiers: unknown },
    { reason: "tiles of the landing without a row in the README", identifiers: unused },
  ].filter((disagreement) => disagreement.identifiers.length > 0);
  if (disagreements.length > 0) {
    throw new Error(
      disagreements
        .map((disagreement) => `${disagreement.reason}: ${disagreement.identifiers.join(", ")}`)
        .join("; "),
    );
  }
  return rows;
}

export const adapters: readonly Adapter[] = checked(rowsOfTheReadme());

export function adapterNamed(identifier: string): Adapter {
  const adapter = adapters.find((candidate) => candidate.identifier === identifier);
  if (adapter === undefined) {
    throw new Error(`The landing shows ${identifier}, which the README does not list`);
  }
  return adapter;
}
