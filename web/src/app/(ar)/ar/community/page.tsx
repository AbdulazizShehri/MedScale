import { CommunityHub } from "@/components/CommunityHub";
import { pageMeta } from "@/lib/site";

export const metadata = pageMeta(
  "/ar/community/",
  "مجتمع MedScale",
  "جرّب مثال FHIR ببيانات مصطنعة، واطرح الأسئلة واقترح تحسينات في نقاشات GitHub.",
  "ar",
);

export default function CommunityPage() {
  return <CommunityHub ar />;
}
