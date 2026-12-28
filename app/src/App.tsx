import { useEffect, useRef, useState, type ComponentType } from "react";
import { MessageSquareLock } from "lucide-react";
import { AiChatDrawer } from "./components/AiChatDrawer";
import { Button } from "./components/ui";
import { useAnalyzerStore } from "./lib/analyzer";
import { useI18n } from "./lib/i18n";
import { DemoBar } from "./components/DemoBar";
import { ErrorBoundary } from "./components/ErrorBoundary";
import { Sidebar } from "./components/Sidebar";
import { Toaster } from "./components/Toaster";
import { UsageNotice } from "./components/UsageNotice";
import { hasStoredLocale, isLocale, useLocaleStore } from "./lib/i18n";
import { isDemo } from "./lib/ipc";
import { usePolicy } from "./lib/queries";
import { useUi, type View } from "./lib/store";
import { Assets } from "./screens/Assets";
import { Home } from "./screens/Home";
import { Incidents } from "./screens/Incidents";
import { Logs } from "./screens/Logs";

const SCREENS: Record<View, ComponentType> = {
  home: Home,
  assets: Assets,
  incidents: Incidents,
  logs: Logs,
};

/** 이 화면에서 언어를 고른 적이 없으면 백엔드 정책의 언어를 따른다. */
function useInitialLocale() {
  const policyLocale = usePolicy().data?.locale;
  useEffect(() => {
    if (isLocale(policyLocale) && !hasStoredLocale()) {
      useLocaleStore.getState().setLocale(policyLocale);
    }
  }, [policyLocale]);
}

export function App() {
  useInitialLocale();
  const { t } = useI18n();
  const preferred = useAnalyzerStore((s) => s.preferredId);
  const [chatOpen, setChatOpen] = useState(false);
  const view = useUi((state) => state.view);
  const main = useRef<HTMLElement>(null);
  const Screen = SCREENS[view];

  useEffect(() => {
    main.current?.scrollTo(0, 0);
  }, [view]);

  return (
    <div className="flex h-full max-md:flex-col">
      <Sidebar />
      <main ref={main} className="@container relative min-w-0 flex-1 overflow-y-auto">
        <div className="flex justify-end px-(--grid-margin) py-2">
          <Button aria-controls="ai-chat" aria-expanded={chatOpen} onClick={() => setChatOpen(!chatOpen)}>
            <MessageSquareLock size={18} aria-hidden="true" />
            {t("chat.title")}
          </Button>
        </div>
        {isDemo && <DemoBar />}
        <div className="mx-auto max-w-(--container-max-lg) p-(--grid-margin)">
          <ErrorBoundary key={view}>
            <Screen />
          </ErrorBoundary>
        </div>
      </main>
      <AiChatDrawer key={preferred} open={chatOpen} onClose={() => setChatOpen(false)} />
      <footer className="shrink-0 bg-ink px-3 py-2 text-center text-(length:--font-size-caption) text-hanji md:hidden">
        © 2026 blueshadow62 · Munjigi · <UsageNotice />
      </footer>
      <Toaster />
    </div>
  );
}
