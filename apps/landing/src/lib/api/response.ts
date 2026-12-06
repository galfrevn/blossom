import { siteUrl } from "@/lib/seo/site";

type Problem = {
  status: number;
  code: string;
  title: string;
  detail: string;
  resolution: string;
};

const discovery = [
  `<${siteUrl}/openapi.json>; rel="service-desc"; type="application/vnd.oai.openapi+json"`,
  `<${siteUrl}/docs/api>; rel="service-doc"; type="text/html"`,
  `<${siteUrl}/.well-known/api-catalog>; rel="api-catalog"`,
].join(", ");

const readingMethods = "GET, HEAD, OPTIONS";

const shared = {
  "Access-Control-Allow-Origin": "*",
  Link: discovery,
};

export function answer(body: object): Response {
  return new Response(JSON.stringify(body), {
    headers: {
      ...shared,
      "Content-Type": "application/json; charset=utf-8",
      "Cache-Control": "public, max-age=0, s-maxage=300",
    },
  });
}

export function problem(request: Request, details: Problem): Response {
  const body = {
    type: `${siteUrl}/docs/api#errors`,
    title: details.title,
    status: details.status,
    detail: details.detail,
    instance: new URL(request.url).pathname,
    code: details.code,
    resolution: details.resolution,
  };
  return new Response(JSON.stringify(body), {
    status: details.status,
    headers: {
      ...shared,
      "Content-Type": "application/problem+json; charset=utf-8",
      "Cache-Control": "no-store",
      ...(details.status === 405 ? { Allow: readingMethods } : {}),
    },
  });
}

export function describeMethods(): Response {
  return new Response(null, {
    status: 204,
    headers: { ...shared, Allow: readingMethods, "Access-Control-Allow-Methods": readingMethods },
  });
}

export function refuseMethod(request: Request): Response {
  return problem(request, {
    status: 405,
    code: "method_not_allowed",
    title: "Method not allowed",
    detail: `The API of the website only reads, and ${request.method} is not GET.`,
    resolution: "Send the request again with GET.",
  });
}

export function missingRoute(request: Request): Response {
  return problem(request, {
    status: 404,
    code: "route_not_found",
    title: "Route not found",
    detail: "This address is not part of the API of the website.",
    resolution: `Read ${siteUrl}/openapi.json for the addresses the API answers.`,
  });
}
