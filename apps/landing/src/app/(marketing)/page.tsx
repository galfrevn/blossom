import { ChangelogSection } from "@/components/sections/changelog/section";
import { FrontierSection } from "@/components/sections/frontier/section";
import { HeroSection } from "@/components/sections/hero/section";
import { LogosSection } from "@/components/sections/logos/section";
import { QuestionsSection } from "@/components/sections/questions/section";
import { Reveal } from "@/components/ui/reveal";
import { StructuredData } from "@/components/seo/structured";
import { questionsFor } from "@/lib/data/questions";
import { getLatestRelease } from "@/lib/github";
import { questionsDataFor } from "@/lib/seo/structured";
import { ShowcaseSection } from "@/components/sections/showcase/section";

export default async function Home() {
  const release = await getLatestRelease();
  const questions = questionsFor(release);
  return (
    <>
      <HeroSection release={release} />
      <LogosSection />
      <ShowcaseSection />
      <FrontierSection />
      <Reveal>
        <QuestionsSection questions={questions} />
      </Reveal>
      <ChangelogSection release={release} />
      <StructuredData data={questionsDataFor(questions)} />
    </>
  );
}
