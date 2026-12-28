import { ArrowLeft } from "lucide-react";
import type { ReactNode } from "react";
import { useI18n } from "../lib/i18n";
import { Button } from "./ui";

/** 넓은 창에서는 목록과 상세를 나란히, 좁은 창에서는 고른 뒤 상세로 바꿔 보여 준다. */
export function MasterDetail({
  list,
  detail,
  picked,
  onBack,
}: {
  list: ReactNode;
  detail: ReactNode;
  picked: boolean;
  onBack: () => void;
}) {
  const { t } = useI18n();
  return (
    <div className="grid items-start gap-(--grid-gutter) @3xl:grid-cols-[minmax(0,5fr)_minmax(0,7fr)]">
      <div className={picked ? "@max-3xl:hidden" : ""}>{list}</div>
      <div
        className={`min-w-0 rounded-(--radius-card) border border-line bg-paper p-(--card-padding) ${picked ? "" : "@max-3xl:hidden"}`}
      >
        <Button variant="quiet" className="mb-3 -ml-3 @3xl:hidden" onClick={onBack}>
          <ArrowLeft size={16} aria-hidden="true" />
          {t("common.back")}
        </Button>
        {detail}
      </div>
    </div>
  );
}
