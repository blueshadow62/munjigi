import { useEffect, useRef, type ComponentType } from "react";
import { DemoBar } from "./components/DemoBar";
import { ErrorBoundary } from "./components/ErrorBoundary";
import { Sidebar } from "./components/Sidebar";
import { Toaster } from "./components/Toaster";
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
  const view = useUi((state) => state.view);
  const main = useRef<HTMLElement>(null);
  const Screen = SCREENS[view];

  useEffect(() => {
    main.current?.scrollTo(0, 0);
  }, [view]);

  return (
    <div className="flex h-full max-md:flex-col">
      <Sidebar />
      <main ref={main} className="relative min-w-0 flex-1 overflow-y-auto">
        {isDemo && <DemoBar />}
        <div className="mx-auto max-w-(--container-max-lg) p-(--grid-margin)">
          <ErrorBoundary key={view}>
            <Screen />
          </ErrorBoundary>
        </div>
      </main>
      <Toaster />
    </div>
  );
}
