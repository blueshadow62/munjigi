import { Component, type ReactNode } from "react";
import { useI18n } from "../lib/i18n";
import { Button } from "./ui";

function Crashed() {
  const { t } = useI18n();
  return (
    <div role="alert" className="mx-auto max-w-lg p-10">
      <h1 className="text-(length:--font-size-h2) leading-(--line-height-h2) font-bold">{t("common.crashed")}</h1>
      <p className="mt-2 mb-4">{t("common.crashed_body")}</p>
      <Button variant="primary" onClick={() => location.reload()}>
        {t("common.reload")}
      </Button>
    </div>
  );
}

export class ErrorBoundary extends Component<{ children: ReactNode }, { failed: boolean }> {
  state = { failed: false };

  static getDerivedStateFromError() {
    return { failed: true };
  }

  render() {
    return this.state.failed ? <Crashed /> : this.props.children;
  }
}
