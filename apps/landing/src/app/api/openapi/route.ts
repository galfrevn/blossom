import { description } from "@/lib/api/description";

export function GET() {
  return new Response(JSON.stringify(description, null, 2), {
    headers: {
      "Access-Control-Allow-Origin": "*",
      "Content-Type": "application/vnd.oai.openapi+json; version=3.1; charset=utf-8",
    },
  });
}
