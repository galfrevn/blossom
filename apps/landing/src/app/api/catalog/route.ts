import { siteUrl } from "@/lib/seo/site";

const description = [{ href: `${siteUrl}/openapi.json`, type: "application/vnd.oai.openapi+json" }];
const guide = [{ href: `${siteUrl}/docs/api`, type: "text/html" }];

const catalog = {
  linkset: ["/api/v1/search", "/api/v1/release"].map((path) => ({
    anchor: `${siteUrl}${path}`,
    "service-desc": description,
    "service-doc": guide,
  })),
};

export function GET() {
  return new Response(JSON.stringify(catalog, null, 2), {
    headers: {
      "Access-Control-Allow-Origin": "*",
      "Content-Type":
        'application/linkset+json; profile="https://www.rfc-editor.org/info/rfc9727"; charset=utf-8',
    },
  });
}
