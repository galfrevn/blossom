import { documentationMarkdown } from "@/lib/markdown/home";

export function GET() {
  return new Response(documentationMarkdown(), {
    headers: { "Content-Type": "text/plain; charset=utf-8" },
  });
}
