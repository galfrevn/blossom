import { downloadDescription } from "@/components/sections/download/data";
import { docsSource } from "@/lib/docs/source";
import { downloadMarkdown } from "@/lib/markdown/download";
import { homeMarkdown } from "@/lib/markdown/home";
import { serveMarkdown, serveMissing } from "@/lib/markdown/serve";
import { siteDescription, siteTitle } from "@/lib/seo/site";

type MarkdownRouteProps = {
  params: Promise<{ slug?: string[] }>;
};

export async function generateStaticParams() {
  return [
    { slug: [] },
    { slug: ["download"] },
    ...docsSource.generateParams().map(({ slug }) => ({ slug: ["docs", ...slug] })),
  ];
}

export async function GET(_request: Request, { params }: MarkdownRouteProps) {
  const { slug = [] } = await params;
  const [section, ...rest] = slug;

  if (section === undefined) {
    return serveMarkdown({
      title: siteTitle,
      description: siteDescription,
      path: "/",
      body: await homeMarkdown(),
    });
  }

  if (section === "download" && rest.length === 0) {
    return serveMarkdown({
      title: "Download Blossom",
      description: downloadDescription,
      path: "/download",
      body: await downloadMarkdown(),
    });
  }

  const page = section === "docs" ? docsSource.getPage(rest) : undefined;
  if (!page) {
    return serveMissing();
  }

  return serveMarkdown({
    title: page.data.title,
    description: page.data.description,
    path: page.url,
    body: page.data.raw,
  });
}
