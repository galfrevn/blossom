import type { Metadata } from "next";
import { downloadDescription } from "@/components/sections/download/data";
import { DownloadHero } from "@/components/sections/download/hero";
import { LaunchSection } from "@/components/sections/download/launch";
import { WaysSection } from "@/components/sections/download/ways";
import { getLatestRelease } from "@/lib/github";
import { sharing } from "@/lib/seo/social";

export const metadata: Metadata = {
  title: "Download",
  description: downloadDescription,
  alternates: { canonical: "/download", types: { "text/markdown": "/download.md" } },
  ...sharing("Download Blossom", downloadDescription, "/download", "/api/social/download"),
};

export default async function DownloadPage() {
  const release = await getLatestRelease();
  return (
    <>
      <DownloadHero release={release} />
      <WaysSection release={release} />
      <LaunchSection />
    </>
  );
}
