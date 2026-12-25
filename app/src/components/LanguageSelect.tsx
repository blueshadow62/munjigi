import { isLocale, LOCALES, useI18n, useLocaleStore } from "../lib/i18n";
import { usePatchPolicy } from "../lib/queries";

/** 화면 언어를 바로 바꾸고, 다음 실행에도 이어지도록 정책 파일에 저장한다. */
export function LanguageSelect({ id, className }: { id?: string; className: string }) {
  const { t, locale } = useI18n();
  const setLocale = useLocaleStore((state) => state.setLocale);
  const patchPolicy = usePatchPolicy();
  return (
    <select
      id={id}
      // id가 있으면 바깥의 <label>이 이름을 준다.
      aria-label={id ? undefined : t("settings.language")}
      className={className}
      value={locale}
      onChange={(event) => {
        const next = event.target.value;
        if (!isLocale(next)) return;
        setLocale(next);
        patchPolicy.mutate({ locale: next });
      }}
    >
      {LOCALES.map(({ id: value, label }) => (
        <option key={value} value={value} lang={value}>
          {label}
        </option>
      ))}
    </select>
  );
}
