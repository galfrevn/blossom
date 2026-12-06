import { homeMarkdown } from "@/lib/markdown/home";

export async function GET() {
  return new Response(await homeMarkdown(), {
    headers: { "Content-Type": "text/plain; charset=utf-8" },
  });
}
