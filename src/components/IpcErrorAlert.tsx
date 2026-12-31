import { AlertCircle, X } from "lucide-react";

import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { selectLastError, useMacroStore } from "@/store/macroStore";

export function IpcErrorAlert() {
  const error = useMacroStore(selectLastError);

  if (error === null) {
    return null;
  }

  return (
    <Alert
      variant="destructive"
      role="alert"
      aria-live="polite"
      className="flex items-start justify-between gap-4"
    >
      <AlertCircle aria-hidden="true" className="mt-0.5 shrink-0" />
      <div className="flex min-w-0 flex-1 flex-col gap-1">
        <AlertTitle className="break-words">
          {error.code}: {error.message}
        </AlertTitle>
        <AlertDescription className="flex min-w-0 flex-col gap-2">
          <span>
            Check that the Prism Macro backend is running, then retry the
            action.
          </span>
          {error.details ? (
            <p
              data-testid="ipc-error-details"
              className="font-mono text-xs break-words text-muted-foreground"
            >
              {error.details}
            </p>
          ) : null}
        </AlertDescription>
      </div>
      <Button
        type="button"
        variant="ghost"
        size="sm"
        aria-label="Dismiss error alert"
        className="shrink-0"
        onClick={() => {
          useMacroStore.getState().clearError();
        }}
      >
        <X data-icon="inline-start" aria-hidden="true" />
        Dismiss Error
      </Button>
    </Alert>
  );
}
