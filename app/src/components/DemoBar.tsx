import { useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import { useI18n } from "../lib/i18n";
import { DEMO_SCENARIOS, setDemoScenario, type DemoScenario } from "../lib/ipc";
import { useUi } from "../lib/store";

export function DemoBar() {
  const { t } = useI18n();
  const client = useQueryClient();
  const [scenario, setScenario] = useState<DemoScenario>("review");
  const change = async (next: DemoScenario) => {
    setScenario(next);
    useUi.setState({ assetId: null, incidentId: null });
    await setDemoScenario(next);
    // 앞 상황에서 점검한 비밀키 목록이 새 상황의 결과로 보이지 않게 지운다.
    await client.resetQueries({ queryKey: ["secrets"] });
    await client.invalidateQueries();
  };
  return (
    <div className="flex flex-wrap items-center justify-between gap-x-6 gap-y-1 border-b border-line bg-hanji px-(--grid-margin) py-2 text-(length:--font-size-body-sm)">
      <p>
        <strong>{t("demo.label")}</strong> · {t("demo.body")}
      </p>
      <label className="flex items-center gap-2 whitespace-nowrap">
        {t("demo.scenario")}
        <select
          className="min-h-(--control-height-default) rounded-(--radius-control) border border-(--color-border-input) bg-(--color-bg-surface) px-2 py-1"
          value={scenario}
          onChange={(event) => void change(event.target.value as DemoScenario)}
        >
          {DEMO_SCENARIOS.map((id) => (
            <option key={id} value={id}>
              {t(`demo.${id}`)}
            </option>
          ))}
        </select>
      </label>
    </div>
  );
}
