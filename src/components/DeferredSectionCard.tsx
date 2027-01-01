import { Button } from "@/components/ui/button";
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui/card";
import { useMacroStore, type NavSection } from "@/store/macroStore";

export interface DeferredSectionCardProps {
  section: Exclude<NavSection, "Dashboard" | "Logs">;
}

export function DeferredSectionCard({ section }: DeferredSectionCardProps) {
  return (
    <Card className="shrink-0">
      <CardHeader>
        <CardTitle className="break-words text-[18px] font-semibold leading-[1.22] text-balance">
          {section} controls are planned for Phase 7
        </CardTitle>
        <CardDescription className="break-words">
          This workspace shell verifies navigation and live IPC status. Return
          to Dashboard or Logs to run and inspect dry-run sessions.
        </CardDescription>
      </CardHeader>
      <CardContent className="flex flex-wrap items-center gap-2">
        <Button
          type="button"
          variant="outline"
          size="sm"
          onClick={() => {
            useMacroStore.getState().setActiveSection("Dashboard");
          }}
        >
          Return to Dashboard
        </Button>
        <Button
          type="button"
          variant="outline"
          size="sm"
          onClick={() => {
            useMacroStore.getState().setActiveSection("Logs");
          }}
        >
          Open Logs
        </Button>
      </CardContent>
    </Card>
  );
}
