import { type Release, releaseDate } from "@/lib/github";
import { agents } from "./adapters";

export type Question = {
  question: string;
  answer: string;
};

const featuredNames = agents.slice(0, 5).map((agent) => agent.name);

function installQuestion(release: Release | undefined): Question {
  return {
    question: "How do I install it and connect my agent?",
    answer: release
      ? `Install Blossom ${release.version}, released on ${releaseDate(release)}, with Homebrew or from the download page. Then connect each agent with one click.`
      : "Blossom is in pre-release and is built from source for now. Once the first version is out, you install it with Homebrew or from the download page, then connect each agent with one click.",
  };
}

export function questionsFor(release: Release | undefined): readonly Question[] {
  return [
    {
      question: "What is Blossom and which agents does it work with?",
      answer: `Blossom turns the MacBook notch into a control center for your AI coding agents: ${featuredNames.join(", ")} and ${agents.length - featuredNames.length} more.`,
    },
    {
      question: "Is Blossom free and open source?",
      answer: "Yes. It is free, with no account, and open source under the MIT license.",
    },
    {
      question: "Does my code leave my Mac?",
      answer: "No. Blossom has no telemetry, and what your agents do stays on your Mac.",
    },
    {
      question: "What do I need to run it?",
      answer:
        "A Mac with Apple silicon and macOS 14 or later. A notch is not required: on a screen without one, Blossom draws its own.",
    },
    installQuestion(release),
  ];
}
