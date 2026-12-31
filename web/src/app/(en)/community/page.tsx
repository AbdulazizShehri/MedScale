import { CommunityHub } from "@/components/CommunityHub";
import { pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/community/",
  "MedScale Community",
  "Try a synthetic FHIR example, ask questions and propose changes in GitHub Discussions.",
  "en",
);

export default function CommunityPage() {
  return <CommunityHub />;
}
