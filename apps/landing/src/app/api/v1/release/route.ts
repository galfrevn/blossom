import { brewInstallCommand } from "@/components/sections/download/data";
import { answer, describeMethods, problem, refuseMethod } from "@/lib/api/response";
import { getLatestRelease } from "@/lib/github";
import { repository } from "@/lib/links";

export async function GET(request: Request) {
  const release = await getLatestRelease();
  if (!release) {
    return problem(request, {
      status: 404,
      code: "release_not_found",
      title: "No release yet",
      detail: "Blossom has no published release yet, and for now it is built from source.",
      resolution: `Build it from source with the steps in ${repository}#try-it, and ask again later.`,
    });
  }

  return answer({
    version: release.version,
    published: release.publishedAt,
    notes: release.page,
    homebrew: brewInstallCommand,
    archive: release.archive ?? null,
  });
}

export {
  refuseMethod as DELETE,
  describeMethods as OPTIONS,
  refuseMethod as PATCH,
  refuseMethod as POST,
  refuseMethod as PUT,
};
