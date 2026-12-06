import type { Metadata } from "next";
import {
  author,
  authorHandle,
  siteDescription,
  siteName,
  siteTitle,
  siteUrl,
  socialImage,
} from "@/lib/seo/site";

const siteKeywords = [
  "Blossom",
  "MacBook notch app",
  "AI coding agents",
  "Claude Code notifications",
  "Claude Code permission requests",
  "Codex notifications",
  "Gemini CLI",
  "Cursor CLI",
  "OpenCode",
  "coding agent monitor for Mac",
  "Dynamic Island for Mac",
  "open source macOS app for developers",
];

const verification: Metadata["verification"] = {
  ...(process.env.GOOGLE_SITE_VERIFICATION ? { google: process.env.GOOGLE_SITE_VERIFICATION } : {}),
  ...(process.env.BING_SITE_VERIFICATION
    ? { other: { "msvalidate.01": process.env.BING_SITE_VERIFICATION } }
    : {}),
};

export const metadata: Metadata = {
  metadataBase: new URL(siteUrl),
  title: { default: siteTitle, template: `%s | ${siteName}` },
  description: siteDescription,
  keywords: siteKeywords,
  applicationName: siteName,
  authors: [author],
  creator: author.name,
  category: "technology",
  alternates: {
    canonical: "/",
    types: { "text/plain": "/llms.txt", "text/markdown": "/index.md" },
  },
  icons: {
    icon: [
      { url: "/favicon.ico", sizes: "16x16 32x32" },
      { url: "/icon.svg", type: "image/svg+xml" },
    ],
    apple: "/branding/touch.png",
  },
  openGraph: {
    type: "website",
    siteName,
    locale: "en_US",
    title: siteTitle,
    description: siteDescription,
    url: "/",
    images: [socialImage],
  },
  verification,
  twitter: {
    card: "summary_large_image",
    creator: authorHandle,
    title: siteTitle,
    description: siteDescription,
    images: [socialImage],
  },
  robots: {
    index: true,
    follow: true,
    googleBot: { "max-image-preview": "large", "max-snippet": -1, "max-video-preview": -1 },
  },
};
