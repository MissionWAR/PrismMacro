import {
  Flower2,
  LayoutDashboard,
  ScrollText,
  Settings,
  ShieldAlert,
  SlidersHorizontal,
  Terminal,
  type LucideIcon,
} from "lucide-react";

import { Separator } from "@/components/ui/separator";
import { cn } from "@/lib/utils";
import {
  selectActiveSection,
  useMacroStore,
  type MacroStore,
  type NavSection,
} from "@/store/macroStore";

interface NavItemDescriptor {
  readonly section: NavSection;
  readonly Icon: LucideIcon;
}

const NAV_ITEMS: readonly NavItemDescriptor[] = [
  { section: "Dashboard", Icon: LayoutDashboard },
  { section: "Gather", Icon: Flower2 },
  { section: "Quests", Icon: ScrollText },
  { section: "Recovery", Icon: ShieldAlert },
  { section: "Calibration", Icon: SlidersHorizontal },
  { section: "Logs", Icon: Terminal },
  { section: "Settings", Icon: Settings },
];

const selectActiveProfile = (state: MacroStore): string =>
  state.snapshot?.activeProfile ?? "default";

export function SidebarNav() {
  const activeSection = useMacroStore(selectActiveSection);
  const activeProfile = useMacroStore(selectActiveProfile);

  return (
    <aside className="flex w-56 shrink-0 flex-col border-r border-sidebar-border bg-sidebar text-sidebar-foreground">
      <div className="flex h-14 shrink-0 items-center px-4 min-w-0">
        <span
          translate="no"
          className="truncate text-[18px] font-semibold leading-[1.22]"
        >
          Prism Macro
        </span>
      </div>
      <Separator />
      <nav
        aria-label="Primary navigation"
        className="flex flex-1 flex-col gap-2 overflow-y-auto p-3"
      >
        {NAV_ITEMS.map(({ section, Icon }) => {
          const isActive = activeSection === section;
          return (
            <button
              key={section}
              type="button"
              aria-current={isActive ? "page" : undefined}
              onClick={() => useMacroStore.getState().setActiveSection(section)}
              className={cn(
                "relative flex h-9 w-full min-w-0 items-center gap-2 rounded-md px-3 text-left text-sm transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring",
                isActive
                  ? "bg-sidebar-accent font-semibold text-sidebar-accent-foreground"
                  : "text-sidebar-foreground hover:bg-sidebar-accent/60",
              )}
            >
              {isActive ? (
                <span
                  aria-hidden="true"
                  className="absolute inset-y-1.5 left-0 w-0.5 rounded-full bg-primary"
                />
              ) : null}
              <Icon
                aria-hidden="true"
                className={cn(
                  "size-4 shrink-0",
                  isActive ? "text-primary" : "text-muted-foreground",
                )}
              />
              <span className="min-w-0 truncate">{section}</span>
            </button>
          );
        })}
      </nav>
      <Separator />
      <div className="flex min-w-0 items-center px-4 py-3 text-xs font-semibold leading-[1.33] text-muted-foreground">
        <span className="min-w-0 truncate">Profile: {activeProfile}</span>
      </div>
    </aside>
  );
}
