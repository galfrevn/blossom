import { dirname, posix } from "node:path";
import type { StructuredData } from "fumadocs-core/mdx-plugins";
import { remarkHeading, remarkStructure } from "fumadocs-core/mdx-plugins";
import type { MetaData, PageData, StaticSource, VirtualFile } from "fumadocs-core/source";
import { loader } from "fumadocs-core/source";
import type { TOCItemType } from "fumadocs-core/toc";
import remarkGfm from "remark-gfm";
import remarkParse from "remark-parse";
import { unified } from "unified";
import type { AdapterDirectoryEntry } from "@/components/docs/directory";
import { guideFolder, referenceFiles } from "./published";

type DocsPageData = PageData & {
  title: string;
  description: string;
  content: string;
  raw: string;
  toc: TOCItemType[];
  structuredData: StructuredData;
  repositoryPath: string;
  adapterIdentifier?: string;
  connectionKind?: string;
};

type DocsSourceConfig = {
  pageData: DocsPageData;
  metaData: MetaData;
};

type MarkdownExtract = {
  title: string;
  description: string;
  body: string;
  toc: TOCItemType[];
  structuredData: StructuredData;
};

const documentationFiles = import.meta.glob<string>("../../../../../documentation/**/*.md", {
  eager: true,
  import: "default",
});

const adapterFiles = import.meta.glob<string>("../../../../../adapters/*/README.md", {
  eager: true,
  import: "default",
});

const guideRootFiles = new Set([
  "README.md",
  "installation.md",
  "privacy.md",
  "privacy/data.md",
  "privacy/network.md",
  "privacy/uninstall.md",
  "permissions.md",
  "troubleshooting.md",
  "changelog.md",
  "api.md",
  "about.md",
  "contact.md",
  "product/notch.md",
  "product/panels.md",
  "product/acting.md",
  "product/command.md",
  "product/vision.md",
]);

const pluginRootFiles = new Set([
  "plugins.md",
  "plugins/building.md",
  "plugins/capabilities.md",
  "plugins/publishing.md",
]);

const adapterDocFiles = new Set(["architecture/adapters.md", "architecture/protocol.md"]);

const pluginDocFiles = new Set(["architecture/plugins.md"]);

const moduleAdapters = new Set(["pi", "omp", "gjc", "amp", "mimo"]);
const serviceAdapters = new Set(["opencode"]);
const pipelineAdapters = new Set(["actions"]);

function inferAdapterConnection(identifier: string): string {
  if (identifier === "mock") {
    return "Development";
  }
  if (pipelineAdapters.has(identifier)) {
    return "Pipelines";
  }
  if (serviceAdapters.has(identifier)) {
    return "Service";
  }
  if (moduleAdapters.has(identifier)) {
    return "Extension";
  }
  return "Hooks";
}

function stripMarkdownInline(text: string): string {
  return text
    .replace(/!\[([^\]]*)\]\([^)]+\)/g, "$1")
    .replace(/\[([^\]]+)\]\([^)]+\)/g, "$1")
    .replace(/`([^`]+)`/g, "$1")
    .replace(/<[^>]+>/g, "")
    .replace(/(\*\*|__|\*|_)(.*?)\1/g, "$2")
    .replace(/\s+/g, " ")
    .trim();
}

function firstSentence(text: string): string {
  return /^.*?[.!?](?=\s|$)/.exec(text)?.[0] ?? text;
}

function extractTitleAndDescription(
  raw: string,
  fallbackTitle: string,
): {
  title: string;
  description: string;
  body: string;
} {
  const lines = raw.replace(/\r\n/g, "\n").split("\n");
  let title = fallbackTitle;
  let titleLineIndex = -1;

  for (let index = 0; index < lines.length; index++) {
    const match = /^#\s+(.+?)\s*$/.exec(lines[index] ?? "");
    if (match?.[1]) {
      title = stripMarkdownInline(match[1]);
      titleLineIndex = index;
      break;
    }
  }

  const bodyLines =
    titleLineIndex >= 0
      ? [...lines.slice(0, titleLineIndex), ...lines.slice(titleLineIndex + 1)]
      : lines;

  let description = "";
  let inCodeFence = false;
  const paragraphLines: string[] = [];

  for (const line of bodyLines) {
    const trimmed = line.trim();
    if (trimmed.startsWith("```")) {
      inCodeFence = !inCodeFence;
      if (paragraphLines.length > 0) {
        break;
      }
      continue;
    }
    if (inCodeFence) {
      continue;
    }
    if (trimmed === "") {
      if (paragraphLines.length > 0) {
        break;
      }
      continue;
    }
    if (
      trimmed.startsWith("#") ||
      trimmed.startsWith("|") ||
      trimmed.startsWith("-") ||
      trimmed.startsWith("*") ||
      trimmed.startsWith(">") ||
      /^\d+\.\s/.test(trimmed)
    ) {
      if (paragraphLines.length > 0) {
        break;
      }
      continue;
    }
    paragraphLines.push(trimmed);
  }

  if (paragraphLines.length > 0) {
    description = firstSentence(stripMarkdownInline(paragraphLines.join(" ")));
  }

  return {
    title,
    description,
    body: bodyLines.join("\n").trimStart(),
  };
}

function parseMetadata(raw: string, fallbackTitle: string): MarkdownExtract {
  const { title, description, body } = extractTitleAndDescription(raw, fallbackTitle);

  const processor = unified()
    .use(remarkParse)
    .use(remarkGfm)
    .use(remarkHeading)
    .use(remarkStructure);

  const file = {
    value: body,
    data: {} as { toc?: TOCItemType[]; structuredData?: StructuredData },
  };
  const tree = processor.parse(body);
  processor.runSync(tree, file as never);

  const toc = Array.isArray(file.data.toc) ? file.data.toc : [];
  const structuredData: StructuredData = file.data.structuredData ?? {
    headings: [],
    contents: [{ heading: undefined, content: description }],
  };

  return { title, description, body, toc, structuredData };
}

function formatFallbackTitle(slug: string): string {
  return (
    slug
      .replace(/\.md$/, "")
      .split("/")
      .at(-1)
      ?.replace(/^./, (character) => character.toUpperCase()) ?? "Documentation"
  );
}

function toPublishedPath(relativeToDocumentation: string): string | undefined {
  if (relativeToDocumentation.startsWith(guideFolder)) {
    return relativeToDocumentation.slice(guideFolder.length);
  }
  return referenceFiles.has(relativeToDocumentation) ? relativeToDocumentation : undefined;
}

function toVirtualDocPath(relativeToDocumentation: string): string {
  const basePath =
    relativeToDocumentation === "README.md"
      ? "index.md"
      : relativeToDocumentation === "privacy.md"
        ? "privacy/index.md"
        : relativeToDocumentation === "plugins.md"
          ? "plugins/index.md"
          : relativeToDocumentation.endsWith("/README.md")
            ? relativeToDocumentation.replace(/\/README\.md$/, "/index.md")
            : relativeToDocumentation;

  if (guideRootFiles.has(relativeToDocumentation)) {
    return `(guide)/${basePath}`;
  }

  if (adapterDocFiles.has(relativeToDocumentation)) {
    return `(adapters)/${basePath}`;
  }

  if (pluginRootFiles.has(relativeToDocumentation) || pluginDocFiles.has(relativeToDocumentation)) {
    return `(plugins)/${basePath}`;
  }

  return `(architecture)/${basePath}`;
}

function buildSourceArtifacts(): {
  files: VirtualFile<DocsSourceConfig>[];
  adapterDirectory: AdapterDirectoryEntry[];
} {
  const files: VirtualFile<DocsSourceConfig>[] = [];
  const docEntries = Object.entries(documentationFiles).toSorted(([left], [right]) =>
    left.localeCompare(right),
  );

  for (const [globPath, raw] of docEntries) {
    const marker = "/documentation/";
    const markerIndex = globPath.indexOf(marker);
    const relativePath = markerIndex >= 0 ? globPath.slice(markerIndex + marker.length) : globPath;
    const publishedPath = toPublishedPath(relativePath);
    if (!publishedPath) {
      continue;
    }

    const virtualPath = toVirtualDocPath(publishedPath);
    const parsed = parseMetadata(raw, formatFallbackTitle(publishedPath));

    files.push({
      type: "page",
      path: virtualPath,
      data: {
        title: parsed.title,
        description: parsed.description,
        content: parsed.body,
        raw,
        toc: parsed.toc,
        structuredData: parsed.structuredData,
        repositoryPath: posix.join("documentation", relativePath),
      },
    });
  }

  const adapterDirectory: AdapterDirectoryEntry[] = [];
  const sortedAdapters = Object.entries(adapterFiles).toSorted(([left], [right]) =>
    left.localeCompare(right),
  );

  for (const [globPath, raw] of sortedAdapters) {
    const segments = globPath.split("/");
    const identifier = segments.at(-2);
    if (!identifier) {
      continue;
    }

    const parsed = parseMetadata(raw, formatFallbackTitle(identifier));
    const connection = inferAdapterConnection(identifier);
    adapterDirectory.push({
      identifier,
      title: parsed.title,
      description: parsed.description,
      connection,
    });

    files.push({
      type: "page",
      path: `(adapters)/adapters/${identifier}.md`,
      data: {
        title: parsed.title,
        description: parsed.description,
        content: parsed.body,
        raw,
        toc: parsed.toc,
        structuredData: parsed.structuredData,
        repositoryPath: `adapters/${identifier}/README.md`,
        adapterIdentifier: identifier,
        connectionKind: connection,
      },
    });
  }

  const adaptersIndexRaw = [
    "# Included Adapters",
    "",
    "Blossom ships adapters for AI coding agents, CLI harnesses, and CI/CD pipelines. Pick any adapter below to see how it connects, what it reports, and how to set it up.",
    "",
    "![Stepping stones across a stream toward a garden gate](/docs/garden.jpg)",
  ].join("\n");
  const adaptersIndexParsed = parseMetadata(adaptersIndexRaw, "Included Adapters");

  files.push({
    type: "page",
    path: "(adapters)/adapters/index.md",
    data: {
      title: adaptersIndexParsed.title,
      description: adaptersIndexParsed.description,
      content: adaptersIndexParsed.body,
      raw: adaptersIndexRaw,
      toc: adaptersIndexParsed.toc,
      structuredData: adaptersIndexParsed.structuredData,
      repositoryPath: "adapters",
    },
  });

  files.push(
    {
      type: "meta",
      path: "meta.json",
      data: {
        title: "Documentation",
        pages: ["(guide)", "(adapters)", "(plugins)", "(architecture)"],
      },
    },
    {
      type: "meta",
      path: "(guide)/meta.json",
      data: {
        root: true,
        title: "Guide",
        description: "Install, workflow & privacy",
        pages: [
          "---Start Here---",
          "index",
          "installation",
          "---Using Blossom---",
          "product/notch",
          "product/panels",
          "product/acting",
          "product/command",
          "product/vision",
          "---Privacy & Trust---",
          "privacy",
          "permissions",
          "---Help & Releases---",
          "troubleshooting",
          "changelog",
          "api",
          "---Project---",
          "about",
          "contact",
        ],
      },
    },
    {
      type: "meta",
      path: "(guide)/privacy/meta.json",
      data: {
        title: "Privacy",
        defaultOpen: true,
        pages: ["index", "data", "network", "uninstall"],
      },
    },
    {
      type: "meta",
      path: "(adapters)/meta.json",
      data: {
        root: true,
        title: "Adapters",
        description: "28 coding agents & CI pipelines",
        pages: [
          "---Overview---",
          "architecture/adapters",
          "architecture/protocol",
          "---Included Adapters---",
          "adapters",
        ],
      },
    },
    {
      type: "meta",
      path: "(adapters)/adapters/meta.json",
      data: {
        title: "All Adapters",
        defaultOpen: true,
        pages: ["index", "..."],
      },
    },
    {
      type: "meta",
      path: "(plugins)/meta.json",
      data: {
        root: true,
        title: "Plugins & SDK",
        description: "Rust, AssemblyScript & JS plugins",
        pages: ["---Build Plugins---", "plugins", "---Host & Runtime---", "architecture/plugins"],
      },
    },
    {
      type: "meta",
      path: "(plugins)/plugins/meta.json",
      data: {
        title: "Writing Plugins",
        defaultOpen: true,
        pages: ["index", "building", "capabilities", "publishing"],
      },
    },
    {
      type: "meta",
      path: "(architecture)/meta.json",
      data: {
        root: true,
        title: "Architecture",
        description: "Core, design system & project",
        pages: [
          "---Core System---",
          "architecture/overview",
          "architecture/pipeline",
          "product/design",
          "product/glossary",
          "---Design & Reference---",
          "design",
          "---Project---",
          "contributing",
          "technologies",
          "quality",
          "licenses",
          "forks",
          "trademarks",
        ],
      },
    },
    {
      type: "meta",
      path: "(architecture)/design/meta.json",
      data: {
        title: "Design System",
        defaultOpen: false,
        pages: ["index", "tokens", "notch", "panels", "components", "settings", "logos", "icon"],
      },
    },
  );

  return { files, adapterDirectory };
}

const built = buildSourceArtifacts();

const staticSource: StaticSource<DocsSourceConfig> = {
  files: built.files,
};

export const adapterDirectoryEntries: readonly AdapterDirectoryEntry[] = built.adapterDirectory;

export const docsSource = loader({
  baseUrl: "/docs",
  source: staticSource,
});

const publishedAddresses = new Map(
  docsSource.getPages().map((page) => [page.data.repositoryPath, page.url]),
);

export function resolveDocsRepositoryPath(
  sourceRepositoryPath: string,
  relativeHref: string,
): string {
  const [targetPath = "", hash] = relativeHref.split("#");
  if (!targetPath) {
    return hash ? `#${hash}` : relativeHref;
  }

  const baseDirectory = sourceRepositoryPath.includes("/") ? dirname(sourceRepositoryPath) : ".";
  const resolved = posix.normalize(posix.join(baseDirectory, targetPath));
  const suffix = hash ? `#${hash}` : "";
  const address = publishedAddresses.get(resolved);
  if (address) {
    return `${address}${suffix}`;
  }

  const normalizedRepoPath = resolved.replace(/^\.\//, "");
  return `https://github.com/galfrevn/blossom/blob/main/${normalizedRepoPath}${suffix}`;
}
