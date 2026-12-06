import { createFromSource } from "fumadocs-core/search/server";
import { answer, describeMethods, problem, refuseMethod } from "@/lib/api/response";
import { docsSource } from "@/lib/docs/source";
import { siteUrl } from "@/lib/seo/site";

const search = createFromSource(docsSource);

const longestQuery = 200;
const mostResults = 50;
const usualResults = 10;

function limitOf(value: string | null): number | undefined {
  if (value === null) {
    return usualResults;
  }
  const limit = Number(value);
  return Number.isInteger(limit) && limit >= 1 && limit <= mostResults ? limit : undefined;
}

export async function GET(request: Request) {
  const parameters = new URL(request.url).searchParams;
  const query = parameters.get("query")?.trim() ?? "";
  if (query.length === 0 || query.length > longestQuery) {
    return problem(request, {
      status: 400,
      code: "invalid_query",
      title: "Invalid query",
      detail: `The parameter query is required and holds from 1 to ${longestQuery} characters.`,
      resolution:
        "Send the request again with what to look for, such as ?query=permission+requests.",
    });
  }

  const limit = limitOf(parameters.get("limit"));
  if (limit === undefined) {
    return problem(request, {
      status: 400,
      code: "invalid_limit",
      title: "Invalid limit",
      detail: `The parameter limit is a whole number from 1 to ${mostResults}.`,
      resolution: `Send the request again with a limit from 1 to ${mostResults}, or without it for ${usualResults} results.`,
    });
  }

  const results = await search.search(query, { limit });
  return answer({
    query,
    results: results.map((result) => ({
      type: result.type,
      url: `${siteUrl}${result.url}`,
      content: result.content,
    })),
  });
}

export {
  refuseMethod as DELETE,
  describeMethods as OPTIONS,
  refuseMethod as PATCH,
  refuseMethod as POST,
  refuseMethod as PUT,
};
