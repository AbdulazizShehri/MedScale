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
  "/ar/product/desktop/",
  "/ar/product/intelligence/",
  "/ar/product/medagent/",
  "/ar/product/documents/",
  "/ar/product/interoperability/",
  "/ar/solutions/",
  "/ar/models/",
  "/ar/research/",
  "/ar/developers/",
  "/ar/developers/cli/",
  "/ar/developers/api-mcp/",
  "/ar/developers/sdks/",
  "/ar/privacy/",
  "/ar/benchmarks/",
  "/ar/changelog/",
  "/ar/security/",
  "/ar/faq/",
  "/ar/about/",
  "/ar/docs/",
  "/ar/community/",
  "/ar/download/",
];

export default function sitemap(): MetadataRoute.Sitemap {
  const origin = siteOrigin.endsWith("/") ? siteOrigin.slice(0, -1) : siteOrigin;
  return ROUTES.map((route) => {
    const pair = BILINGUAL_PAIRS[route];
    const weekly = route === "/" || route === "/ar/" || route === "/download/" || route === "/ar/download/";
    const highPriority =
      route === "/" || route === "/ar/"
        ? 1.0
        : route === "/download/" || route === "/ar/download/" || route === "/product/" || route === "/ar/product/"
          ? 0.9
          : 0.7;
    return {
      url: `${origin}${route}`,
      changeFrequency: weekly ? "weekly" : "monthly",
      priority: highPriority,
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
