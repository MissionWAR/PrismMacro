import { useEffect } from "react";

import { ControlBar } from "@/components/ControlBar";
import { DeferredSectionCard } from "@/components/DeferredSectionCard";
import { IpcErrorAlert } from "@/components/IpcErrorAlert";
import { LogStream } from "@/components/LogStream";
import { SidebarNav } from "@/components/SidebarNav";
import { StatusSummary } from "@/components/StatusSummary";
import {
  selectActiveSection,
  selectHasError,
  useMacroStore,
} from "@/store/macroStore";

export function App() {
  const activeSection = useMacroStore(selectActiveSection);
  const hasError = useMacroStore(selectHasError);

  useEffect(() => useMacroStore.getState().connectBackend(), []);

  return (
    <div className="flex h-screen w-full overflow-hidden overflow-x-hidden bg-background text-foreground">
      <SidebarNav />
      <div className="flex min-w-0 flex-1 flex-col overflow-hidden">
        <ControlBar />
        <main className="flex min-h-0 min-w-0 flex-1 flex-col gap-6 overflow-y-auto overflow-x-hidden p-6">
          {hasError ? <IpcErrorAlert /> : null}
          <h1 className="text-[18px] font-semibold leading-[1.22] text-balance">
            {activeSection}
          </h1>
          {activeSection === "Dashboard" ? (
            <>
              <StatusSummary />
              <LogStream />
            </>
          ) : activeSection === "Logs" ? (
            <LogStream fullHeight />
          ) : (
            <DeferredSectionCard section={activeSection} />
          )}
        </main>
      </div>
    </div>
  );
}
