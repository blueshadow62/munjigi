import { useMemo } from "react";
import { useI18n } from "../lib/i18n";
import { countHidden, splitHidden } from "../lib/unicode";

function Segments({ text }: { text: string }) {
  const segments = useMemo(() => splitHidden(text), [text]);
  return segments.map((segment, index) =>
    segment.type === "hidden" ? (
      <span key={index} className="hidden-char">
        {segment.value}
      </span>
    ) : (
      segment.value
    ),
  );
}

interface SafeTextViewProps {
  text: string;
  /** inline: 문장 속 값, block: 발췌, diff: 줄 앞의 +/-를 색과 함께 보여 주는 비교 */
  variant?: "inline" | "block" | "diff";
  truncated?: boolean;
  className?: string;
}

/**
 * 검사 대상에서 온 글자는 모두 이 컴포넌트로 그린다.
 * React 텍스트 노드로 넣으므로 HTML·Markdown·링크로 해석되지 않고, 숨은 문자는 [U+XXXX]로 드러난다.
 */
export function SafeTextView({
  text,
  variant = "inline",
  truncated = false,
  className = "",
}: SafeTextViewProps) {
  const { t, formatNumber } = useI18n();

  if (variant === "inline") {
    // bdi: 오른쪽에서 왼쪽으로 쓰는 글자가 섞여도 바깥 문장의 순서가 바뀌지 않는다.
    return (
      <bdi className={className}>
        <Segments text={text} />
      </bdi>
    );
  }

  const hidden = countHidden(text);
  const lines = text.replace(/\r\n/g, "\n").split("\n");
  return (
    <div className={className}>
      <pre
        dir="ltr"
        tabIndex={0}
        className="max-h-72 overflow-auto rounded-(--radius-control) border border-line bg-(--color-bg-subtle) px-3 py-2 font-mono text-(length:--font-size-body-sm) leading-relaxed break-all whitespace-pre-wrap"
      >
        {variant === "block" ? (
          <Segments text={text} />
        ) : (
          lines.map((line, index) => (
            <span key={index} className={`block px-1 ${diffLineClass(line)}`}>
              <Segments text={line} />
              {line === "" && " "}
            </span>
          ))
        )}
      </pre>
      {(hidden > 0 || truncated) && (
        <p className="mt-1.5 flex flex-wrap gap-x-4 text-(length:--font-size-body-sm) text-ink-soft">
          {hidden > 0 && (
            <span className="font-semibold text-block-deep">
              {t("excerpt.hidden", { n: formatNumber(hidden) })}
            </span>
          )}
          {truncated && <span>{t("excerpt.truncated")}</span>}
        </p>
      )}
    </div>
  );
}

function diffLineClass(line: string) {
  if (line.startsWith("+++") || line.startsWith("---") || line.startsWith("@@")) {
    return "text-ink-soft";
  }
  if (line.startsWith("+")) return "bg-(--color-tone-ok-bg)";
  if (line.startsWith("-")) return "bg-(--color-tone-blocked-bg)";
  return "";
}
