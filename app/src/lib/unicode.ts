/**
 * 눈에 보이지 않거나 글의 순서를 바꾸는 문자.
 * 필수 대상(zero-width, bidi 제어)에 더해 같은 속임수에 쓰이는 제어 문자·태그 문자도 포함한다.
 * 소스에 실제 문자를 넣으면 검토할 때 보이지 않으므로 이스케이프로 적는다.
 */
const HIDDEN =
  /[\u0000-\u0008\u000B-\u001F\u007F-\u009F\u00AD\u034F\u061C\u115F\u1160\u17B4\u17B5\u180B-\u180F\u200B-\u200F\u2028-\u202E\u2060-\u206F\u3164\uFE00-\uFE0E\uFEFF\uFFA0\uFFF9-\uFFFB\u{E0000}-\u{E01EF}]/gu;

export type TextSegment = { type: "text"; value: string } | { type: "hidden"; value: string };

export function codepointLabel(char: string): string {
  const code = char.codePointAt(0) ?? 0;
  return `[U+${code.toString(16).toUpperCase().padStart(4, "0")}]`;
}

export function splitHidden(input: string): TextSegment[] {
  const segments: TextSegment[] = [];
  // Windows 줄바꿈의 CR은 속임수가 아니므로 표시 대상에서 뺀다.
  const text = input.replace(/\r\n/g, "\n");
  let cursor = 0;
  for (const match of text.matchAll(HIDDEN)) {
    if (match.index > cursor) segments.push({ type: "text", value: text.slice(cursor, match.index) });
    segments.push({ type: "hidden", value: codepointLabel(match[0]) });
    cursor = match.index + match[0].length;
  }
  if (cursor < text.length) segments.push({ type: "text", value: text.slice(cursor) });
  return segments;
}

export function countHidden(input: string): number {
  return splitHidden(input).filter((segment) => segment.type === "hidden").length;
}

/** aria-label처럼 문자열만 받는 자리에 쓰는 안전한 표현. */
export function toVisibleString(input: string): string {
  return splitHidden(input)
    .map((segment) => segment.value)
    .join("");
}
