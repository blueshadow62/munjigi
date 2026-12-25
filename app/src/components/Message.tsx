import { Fragment } from "react";
import type { Params } from "../bindings";
import { isMessageKey, useI18n, type MessageKey } from "../lib/i18n";
import { SafeTextView } from "./SafeTextView";

/** 신뢰할 수 없는 params를 문장에 끼울 때 쓴다. 값마다 SafeTextView를 거친다. */
export function Message({ id, params }: { id: MessageKey; params: Params }) {
  const { t } = useI18n();
  return t(id)
    .split(/(\{\w+\})/g)
    .map((part, index) => {
      if (!/^\{\w+\}$/.test(part)) return <Fragment key={index}>{part}</Fragment>;
      const name = part.slice(1, -1);
      const value = Object.hasOwn(params, name) ? params[name] : undefined;
      if (value === undefined) return <Fragment key={index}>{t("common.unknown")}</Fragment>;
      const capabilityKey = `capability.${value}`;
      if (name === "capability" && isMessageKey(capabilityKey)) {
        return <Fragment key={index}>{t(capabilityKey)}</Fragment>;
      }
      return <SafeTextView key={index} text={value} className="font-semibold" />;
    });
}

export function RuleText({
  ruleId,
  part,
  params,
}: {
  ruleId: string;
  part: "title" | "body";
  params: Params;
}) {
  const key = `rule.${ruleId}.${part}`;
  return <Message id={isMessageKey(key) ? key : `rule.unknown.${part}`} params={params} />;
}
