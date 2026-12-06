import { siteUrl } from "@/lib/seo/site";

type Document = {
  title: string;
  description: string;
  path: string;
  body: string;
};

const missing = [
  "# Page not found",
  "",
  "This address holds no page of the website of Blossom. It may be mistyped, or the page may have moved. These lead back to what exists:",
  "",
  `- [What Blossom is and every page of its documentation](${siteUrl}/llms.txt)`,
  `- [The documentation](${siteUrl}/docs.md)`,
  `- [Search the documentation](${siteUrl}/api/v1/search?query=notch)`,
  `- [The sitemap](${siteUrl}/sitemap.xml)`,
  `- [Download Blossom](${siteUrl}/download.md)`,
].join("\n");

function respond(body: string, status: number): Response {
  return new Response(body, {
    status,
    headers: { "Content-Type": "text/markdown; charset=utf-8", Vary: "Accept" },
  });
}

export function serveMarkdown({ title, description, path, body }: Document): Response {
  const frontmatter = [
    "---",
    `title: ${JSON.stringify(title)}`,
    `description: ${JSON.stringify(description)}`,
    `canonical: ${siteUrl}${path}`,
    "---",
  ].join("\n");
  return respond(`${frontmatter}\n\n${body}\n`, 200);
}

export function serveMissing(): Response {
  return respond(`${missing}\n`, 404);
}
