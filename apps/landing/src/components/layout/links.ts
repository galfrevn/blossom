import {
  BookOpen,
  Bot,
  Braces,
  Code,
  Layers,
  type LucideIcon,
  Plug,
  Puzzle,
  ShieldCheck,
} from "lucide-react";
import { documentation, file, repository } from "@/lib/links";
import { author } from "@/lib/seo/site";

export type NavigationLink = {
  label: string;
  href: string;
  isExternal: boolean;
};

export type MenuLink = NavigationLink & {
  description: string;
  icon: LucideIcon;
};

type NavigationEntry =
  | {
      kind: "link";
      label: string;
      href: string;
      isExternal: boolean;
    }
  | {
      kind: "group";
      label: string;
      links: readonly MenuLink[];
    };

export type Column = {
  title: string;
  links: readonly NavigationLink[];
};

export const navigation: readonly NavigationEntry[] = [
  {
    kind: "group",
    label: "Product",
    links: [
      {
        label: "Agents",
        description: "Claude Code, Codex and more",
        href: "/#logos",
        icon: Bot,
        isExternal: false,
      },
      {
        label: "Permission requests",
        description: "Answer without switching",
        href: "/#requests",
        icon: ShieldCheck,
        isExternal: false,
      },
      {
        label: "Sessions",
        description: "All of them in one place",
        href: "/#sessions",
        icon: Layers,
        isExternal: false,
      },
      {
        label: "Plugins",
        description: "Your own tools, sandboxed",
        href: "/#plugins",
        icon: Puzzle,
        isExternal: false,
      },
    ],
  },
  {
    kind: "group",
    label: "Developers",
    links: [
      {
        label: "Documentation",
        description: "Install and connect",
        href: documentation("README.md"),
        icon: BookOpen,
        isExternal: false,
      },
      {
        label: "Adapters",
        description: "Bring any agent",
        href: "/docs/adapters",
        icon: Plug,
        isExternal: false,
      },
      {
        label: "Plugin guide",
        description: "Rust, JavaScript or AssemblyScript",
        href: documentation("plugins.md"),
        icon: Code,
        isExternal: false,
      },
      {
        label: "Protocol",
        description: "JSON-RPC over stdio",
        href: documentation("architecture/protocol.md"),
        icon: Braces,
        isExternal: false,
      },
    ],
  },
  { kind: "link", label: "Changelog", href: "/#changelog", isExternal: false },
];

export const footerColumns: readonly Column[] = [
  {
    title: "Product",
    links: [
      { label: "Requests", href: "/#requests", isExternal: false },
      { label: "Sessions", href: "/#sessions", isExternal: false },
      { label: "Agents", href: "/#logos", isExternal: false },
      { label: "Plugins", href: "/#plugins", isExternal: false },
      { label: "Download", href: "/download", isExternal: false },
    ],
  },
  {
    title: "Developers",
    links: [
      { label: "Documentation", href: documentation("README.md"), isExternal: false },
      { label: "Plugin guide", href: documentation("plugins.md"), isExternal: false },
      { label: "Protocol", href: documentation("architecture/protocol.md"), isExternal: false },
      { label: "Contributing", href: documentation("contributing.md"), isExternal: false },
      { label: "Website API", href: "/docs/api", isExternal: false },
    ],
  },
  {
    title: "Project",
    links: [
      { label: "About", href: "/docs/about", isExternal: false },
      { label: "Changelog", href: documentation("changelog.md"), isExternal: false },
      { label: "Roadmap", href: documentation("roadmap/README.md"), isExternal: true },
      { label: "Privacy", href: documentation("privacy.md"), isExternal: false },
      { label: "License", href: file("LICENSE"), isExternal: true },
      { label: "Trademarks", href: documentation("trademarks.md"), isExternal: false },
    ],
  },
  {
    title: "Community",
    links: [
      { label: "GitHub", href: repository, isExternal: true },
      { label: "Issues", href: `${repository}/issues`, isExternal: true },
      { label: "Contact", href: "/docs/contact", isExternal: false },
      { label: "X", href: author.url, isExternal: true },
    ],
  },
];
