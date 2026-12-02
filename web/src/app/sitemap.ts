import type { MetadataRoute } from "next";
import { BILINGUAL_PAIRS, siteOrigin } from "@/lib/site";

export const dynamic = "force-static";

const ROUTES = [
  "/",
  "/product/",
  "/product/desktop/",
  "/product/intelligence/",
  "/product/medagent/",
  "/product/documents/",
  "/product/interoperability/",
  "/solutions/",
  "/models/",
  "/research/",
  "/developers/",
  "/developers/cli/",
  "/developers/api-mcp/",
  "/developers/sdks/",
  "/privacy/",
  "/benchmarks/",
  "/changelog/",
  "/security/",
  "/faq/",
  "/about/",
  "/docs/",
  "/community/",
  "/download/",
  "/ar/",
  "/ar/product/",
  "/ar/privacy/",
  "/ar/models/",
  "/ar/download/",
];

export default function sitemap(): MetadataRoute.Sitemap {
  const origin = siteOrigin.endsWith("/") ? siteOrigin.slice(0, -1) : siteOrigin;
  return ROUTES.map((route) => {
    const pair = BILINGUAL_PAIRS[route];
    return {
      url: `${origin}${route}`,
      changeFrequency: route === "/" || route === "/download/" ? "weekly" : "monthly",
      priority: route === "/" ? 1.0 : route === "/download/" || route === "/product/" ? 0.9 : 0.7,
      ...(pair
        ? {
            alternates: {
              languages: {
                en: `${origin}${pair.en}`,
                ar: `${origin}${pair.ar}`,
              },
            },
          }
        : {}),
    };
  });
}
