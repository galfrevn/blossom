import { repository } from "@/lib/links";
import { siteUrl } from "@/lib/seo/site";

const problemResponse = (description: string) => ({
  description,
  content: {
    "application/problem+json": { schema: { $ref: "#/components/schemas/Problem" } },
  },
});

const refusedMethod = problemResponse("The method is not GET.");

export const description = {
  openapi: "3.1.0",
  info: {
    title: "Blossom website API",
    version: "1.0.0",
    summary: "Search the documentation of Blossom and read its latest release.",
    description:
      "A public, read-only API for assistants and scripts that answer questions about Blossom, the Mac app that puts AI coding agents in the MacBook notch. It needs no key and no account. It is not the way an agent talks to the app: that is the adapter protocol, JSON-RPC 2.0 over stdio. Every address starts with /api/v1; a change that breaks gets /api/v2, and a version that is going to be removed sends the headers Deprecation and Sunset for at least six months first.",
    license: { name: "MIT", url: `${repository}/blob/main/LICENSE` },
    contact: { name: "Blossom on GitHub", url: `${repository}/issues` },
  },
  externalDocs: {
    description: "The guide of the API: errors, versions and limits",
    url: `${siteUrl}/docs/api`,
  },
  servers: [{ url: siteUrl, description: "The website of Blossom" }],
  security: [],
  tags: [
    { name: "Documentation", description: "Search the documentation of Blossom." },
    { name: "Releases", description: "Read the latest release of Blossom." },
  ],
  paths: {
    "/api/v1/search": {
      get: {
        operationId: "searchDocumentation",
        tags: ["Documentation"],
        summary: "Search the documentation",
        description:
          "Returns the pages, headings and paragraphs of the documentation of Blossom that match a query, the best match first. Read a result as Markdown by adding .md to the address of its page. It only reads: it takes no body and no idempotency key, starts no job, and is not paged, since limit is the most it returns.",
        security: [],
        parameters: [
          {
            in: "query",
            name: "query",
            required: true,
            description: "What to look for, in plain words.",
            schema: { type: "string", minLength: 1, maxLength: 200 },
            example: "permission requests",
          },
          {
            in: "query",
            name: "limit",
            required: false,
            description: "How many results to return at most.",
            schema: { type: "integer", minimum: 1, maximum: 50, default: 10 },
            example: 5,
          },
        ],
        responses: {
          "200": {
            description: "The results that match, the best first",
            content: {
              "application/json": { schema: { $ref: "#/components/schemas/SearchResults" } },
            },
          },
          "400": problemResponse("The query or the limit is missing or invalid."),
          "405": refusedMethod,
        },
      },
    },
    "/api/v1/release": {
      get: {
        operationId: "getLatestRelease",
        tags: ["Releases"],
        summary: "Get the latest release",
        description:
          "Returns the latest published release of Blossom: its version, the day it was published, its notes, the Homebrew command that installs it and the archive to download. It reads one resource: it takes no body and no idempotency key, starts no job and is not paged.",
        security: [],
        parameters: [],
        responses: {
          "200": {
            description: "The latest release",
            content: {
              "application/json": { schema: { $ref: "#/components/schemas/Release" } },
            },
          },
          "404": problemResponse("Blossom has no published release yet."),
          "405": refusedMethod,
        },
      },
    },
  },
  components: {
    schemas: {
      SearchResults: {
        type: "object",
        additionalProperties: false,
        required: ["query", "results"],
        properties: {
          query: { type: "string", description: "The query that was searched." },
          results: {
            type: "array",
            description: "The matches, the best first.",
            items: { $ref: "#/components/schemas/SearchResult" },
          },
        },
      },
      SearchResult: {
        type: "object",
        additionalProperties: false,
        required: ["type", "url", "content"],
        properties: {
          type: {
            type: "string",
            enum: ["page", "heading", "text"],
            description: "Whether the match is the title of a page, a heading or a paragraph.",
          },
          url: {
            type: "string",
            format: "uri",
            description:
              "The address of the page, with the anchor of the heading when there is one.",
          },
          content: { type: "string", description: "The text that matched." },
        },
      },
      Release: {
        type: "object",
        additionalProperties: false,
        required: ["version", "published", "notes", "homebrew", "archive"],
        properties: {
          version: {
            type: "string",
            description: "The version, without a leading v.",
            example: "0.1.0",
          },
          published: {
            type: "string",
            format: "date-time",
            description: "When the release was published.",
          },
          notes: {
            type: "string",
            format: "uri",
            description: "The page of the release on GitHub.",
          },
          homebrew: {
            type: "string",
            description: "The command that installs Blossom with Homebrew.",
          },
          archive: {
            description: "The ZIP of the app, or null when the release attaches none.",
            oneOf: [{ $ref: "#/components/schemas/Archive" }, { type: "null" }],
          },
        },
      },
      Archive: {
        type: "object",
        additionalProperties: false,
        required: ["name", "url", "size"],
        properties: {
          name: { type: "string", description: "The name of the file." },
          url: { type: "string", format: "uri", description: "Where to download it." },
          size: { type: "integer", description: "Its size in bytes." },
        },
      },
      Problem: {
        type: "object",
        description: "An error, as RFC 9457 describes it.",
        required: ["type", "title", "status", "detail", "instance", "code", "resolution"],
        properties: {
          type: {
            type: "string",
            format: "uri",
            description: "The page that explains the errors.",
          },
          title: { type: "string", description: "The error in a few words." },
          status: { type: "integer", minimum: 400, maximum: 599, description: "The HTTP status." },
          detail: { type: "string", description: "What went wrong with this request." },
          instance: { type: "string", description: "The path that was asked for." },
          code: {
            type: "string",
            description: "A name for the error that never changes.",
            enum: [
              "invalid_query",
              "invalid_limit",
              "release_not_found",
              "route_not_found",
              "method_not_allowed",
            ],
          },
          resolution: { type: "string", description: "What to do next." },
        },
      },
    },
  },
};
