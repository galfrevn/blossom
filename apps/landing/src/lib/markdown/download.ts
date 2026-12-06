import { cacheLife } from "next/cache";
import { brewInstallCommand, downloadDescription } from "@/components/sections/download/data";
import { getLatestRelease, releaseDate } from "@/lib/github";
import { repository } from "@/lib/links";
import { siteUrl } from "@/lib/seo/site";

export async function downloadMarkdown(): Promise<string> {
  "use cache";
  cacheLife("release");

  const release = await getLatestRelease();
  const source = `- Build from source: clone the repository and build it with Xcode 16, Bun and rustup, with [these steps](${repository}#try-it).`;

  return [
    "# Download Blossom",
    "",
    `> ${downloadDescription}`,
    "",
    ...(release
      ? [
          `Blossom ${release.version} was released on ${releaseDate(release)}.`,
          "",
          `- Homebrew: \`${brewInstallCommand}\` adds the tap and installs Blossom in Applications.`,
          release.archive
            ? `- Download: [${release.archive.name}](${release.archive.url}). Move Blossom.app to Applications before you open it; it updates itself from then on.`
            : `- Download: the ZIP attached to [the release](${release.page}). Move Blossom.app to Applications before you open it; it updates itself from then on.`,
          source,
        ]
      : [
          "Blossom has no release yet. Homebrew and the download come with the first one.",
          "",
          source,
        ]),
    "",
    `[Installing Blossom](${siteUrl}/docs/installation.md) says what it needs, how the first launch is allowed, how it updates itself and how to remove it.`,
  ].join("\n");
}
