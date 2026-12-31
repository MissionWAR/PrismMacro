import type { NavSection } from "@/store/macroStore";

export interface DeferredSectionCardProps {
  section: Exclude<NavSection, "Dashboard" | "Logs">;
}

export function DeferredSectionCard({
  section: _section,
}: DeferredSectionCardProps) {
  return <section data-testid="deferred-section-stub" />;
}
