import type { NextConfig } from "next";

const isDevelopment = process.env.NODE_ENV === "development";

const contentSecurityPolicy = [
  "default-src 'self'",
  `script-src 'self' 'unsafe-inline'${isDevelopment ? " 'unsafe-eval'" : ""}`,
  "style-src 'self' 'unsafe-inline'",
  "img-src 'self' data:",
  "font-src 'self'",
  "media-src 'self'",
  `connect-src 'self'${isDevelopment ? " ws:" : ""}`,
  "object-src 'none'",
  "base-uri 'self'",
  "form-action 'self'",
  "frame-ancestors 'none'",
].join("; ");

const securityHeaders = [
  { key: "Content-Security-Policy", value: contentSecurityPolicy },
  { key: "Strict-Transport-Security", value: "max-age=63072000; includeSubDomains" },
  { key: "Cross-Origin-Opener-Policy", value: "same-origin" },
  { key: "X-Frame-Options", value: "DENY" },
  { key: "X-Content-Type-Options", value: "nosniff" },
  { key: "Referrer-Policy", value: "strict-origin-when-cross-origin" },
  { key: "Permissions-Policy", value: "camera=(), microphone=(), geolocation=()" },
];

const discoveryLinks = [
  '</llms.txt>; rel="describedby"; type="text/plain"',
  '</index.md>; rel="alternate"; type="text/markdown"',
  '</sitemap.xml>; rel="sitemap"; type="application/xml"',
  '</openapi.json>; rel="service-desc"; type="application/vnd.oai.openapi+json"',
  '</docs/api>; rel="service-doc"; type="text/html"',
  '</.well-known/api-catalog>; rel="api-catalog"',
].join(", ");

const negotiated = [{ key: "Vary", value: "Accept" }];

const acceptsMarkdown = [
  { type: "header" as const, key: "accept", value: "(.*)text/markdown(.*)" },
];

const configuration: NextConfig = {
  cacheComponents: true,
  cacheLife: {
    release: { stale: 300, revalidate: 900, expire: 86400 },
  },
  partialPrefetching: true,
  reactCompiler: true,
  poweredByHeader: false,
  productionBrowserSourceMaps: true,
  images: {
    formats: ["image/avif", "image/webp"],
    qualities: [75, 90],
  },
  turbopack: {
    rules: {
      "*.css": {
        loaders: ["@tailwindcss/turbopack"],
        as: "*.css",
      },
      "*.md": {
        type: "text",
      },
    },
  },
  async redirects() {
    return [
      { source: "/about", destination: "/docs/about", permanent: true },
      { source: "/contact", destination: "/docs/contact", permanent: true },
    ];
  },
  async rewrites() {
    return {
      beforeFiles: [
        { source: "/", has: acceptsMarkdown, destination: "/api/markdown" },
        { source: "/download", has: acceptsMarkdown, destination: "/api/markdown/download" },
        { source: "/docs", has: acceptsMarkdown, destination: "/api/markdown/docs" },
        {
          source: "/docs/:path([^.]+)",
          has: acceptsMarkdown,
          destination: "/api/markdown/docs/:path",
        },
      ],
      afterFiles: [
        { source: "/llms-full.txt", destination: "/api/llms/full" },
        { source: "/llms.txt", destination: "/api/llms" },
        { source: "/docs/llms.txt", destination: "/api/llms/docs" },
        { source: "/openapi.json", destination: "/api/openapi" },
        { source: "/.well-known/api-catalog", destination: "/api/catalog" },
        { source: "/index.md", destination: "/api/markdown" },
        { source: "/download.md", destination: "/api/markdown/download" },
        { source: "/docs.md", destination: "/api/markdown/docs" },
        { source: "/docs/:path*.md", destination: "/api/markdown/docs/:path*" },
      ],
      fallback: [
        { source: "/:path([^.]+)", has: acceptsMarkdown, destination: "/api/markdown/:path" },
      ],
    };
  },
  async headers() {
    return [
      { source: "/(.*)", headers: securityHeaders },
      { source: "/", headers: [...negotiated, { key: "Link", value: discoveryLinks }] },
      { source: "/download", headers: negotiated },
      { source: "/docs/:path*", headers: negotiated },
    ];
  },
};

export default configuration;
