export const GITHUB_URL = /^https:\/\/github\.com\/[\w-]+\/[\w.-]+(\/[^\s?#]*)?$/;
// UNC(\\server) 경로는 열기만 해도 Windows 로그인 정보가 상대 서버로 나갈 수 있어 받지 않는다.
export const LOCAL_FOLDER = /^[A-Za-z]:[\\/][^<>:"|?*\u0000-\u001F]*$/;

const NPM_PACKAGE = /^(@[\w.~-]+\/)?[\w.~-]+(@[\w.^~<>=*+-]+)?$/;
// 숫자로 된 값(예: --python 3.12)을 패키지 이름으로 잘못 검사하지 않도록 글자를 요구한다.
const PYPI_PACKAGE = /^(?=.*[A-Za-z])[\w.-]+(\[[\w.,-]+\])?((==|>=|<=|~=|<|>|@)[\w.*+-]+)?$/;

/** Windows '경로로 복사'는 경로를 따옴표로 감싼다. */
export const unquote = (raw: string) => raw.trim().replace(/^"(.*)"$/, "$1");

/** 백엔드(`github_scan.rs`)처럼 옵션을 건너뛴 첫 낱말을 패키지로 본다. */
function packageToken(tokens: string[]) {
  return tokens.find((token) => !token.startsWith("-"))?.replace(/^["']+|["']+$/g, "") ?? "";
}

/** 붙여넣은 값을 백엔드가 받는 형식으로 다듬는다. 지원하지 않는 값이면 null을 돌려준다. */
export function normalizeScanInput(raw: string): string | null {
  const value = unquote(raw);
  if (LOCAL_FOLDER.test(value)) return value;

  if (/^(https?:\/\/)?(www\.)?github\.com\//i.test(value)) {
    const url = value
      .replace(/^(https?:\/\/)?(www\.)?github\.com\//i, "https://github.com/")
      .replace(/[?#].*$/, "");
    return GITHUB_URL.test(url) ? url : null;
  }

  const tokens = value.split(/\s+/);
  const runner = tokens[0].toLowerCase();
  if (["npx", "pnpx", "bunx"].includes(runner)) {
    return NPM_PACKAGE.test(packageToken(tokens.slice(1))) ? value : null;
  }
  const isPip = ["pip", "pip3"].includes(runner) && tokens[1] === "install";
  if (runner === "uvx" || isPip) {
    return PYPI_PACKAGE.test(packageToken(tokens.slice(isPip ? 2 : 1))) ? value : null;
  }
  return null;
}
