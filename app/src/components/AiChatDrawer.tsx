import { useQueryClient } from "@tanstack/react-query";
import { MessageSquareLock, Send, Trash2, X } from "lucide-react";
import { useEffect, useLayoutEffect, useRef, useState } from "react";
import type { AssetDetail, IncidentDetail, Overview } from "../bindings";
import { pickAnalyzer, useAnalyzerStore } from "../lib/analyzer";
import { useI18n } from "../lib/i18n";
import { ipc, type ChatMessage } from "../lib/ipc";
import { useAiAnalyzers } from "../lib/queries";
import { useUi } from "../lib/store";
import { AnalyzerName } from "./AnalyzerName";
import { SafeTextView } from "./SafeTextView";
import { Button } from "./ui";

function screenSummary(cache: ReturnType<typeof useQueryClient>) {
  const { view, assetId, incidentId } = useUi.getState();
  const overview = cache.getQueryData<Overview>(["overview"]);
  const asset = view === "assets" && assetId
    ? cache.getQueryData<AssetDetail>(["asset", assetId])?.summary : undefined;
  const incident = view === "incidents" && incidentId
    ? cache.getQueryData<IncidentDetail>(["incident", incidentId])?.summary : undefined;
  return JSON.stringify({
    view, status: overview?.status, pending: overview?.pendingIncidentsCount,
    kind: asset?.kind ?? incident?.kind, level: asset?.actionLevel ?? incident?.actionLevel,
    findings: asset?.findingsCount, capabilities: asset?.capabilities, rule: incident?.titleRuleId,
  });
}

export function AiChatDrawer({ open, onClose }: { open: boolean; onClose: () => void }) {
  const { t, locale } = useI18n();
  const cache = useQueryClient();
  const analyzers = useAiAnalyzers();
  const preferred = useAnalyzerStore((s) => s.preferredId);
  const current = pickAnalyzer(analyzers.data ?? [], preferred);
  const dialog = useRef<HTMLDialogElement>(null);
  const input = useRef<HTMLTextAreaElement>(null);
  const log = useRef<HTMLDivElement>(null);
  const [draft, setDraft] = useState("");
  const [messages, setMessages] = useState<ChatMessage[]>([]);
  const [pending, setPending] = useState(false);
  const [failed, setFailed] = useState(false);
  const provider = useRef<string | null>(null);

  useLayoutEffect(() => {
    const panel = dialog.current!;
    if (!open) return;
    const desktop = window.matchMedia("(min-width: 64rem)");
    function show() {
      panel.close();
      if (desktop.matches) panel.show();
      else panel.showModal();
    }
    show();
    desktop.addEventListener("change", show);
    return () => {
      desktop.removeEventListener("change", show);
      panel.close();
    };
  }, [open]);

  useEffect(() => {
    if (open && log.current) log.current.scrollTop = log.current.scrollHeight;
  }, [messages, open, pending]);

  function settings() {
    onClose();
    useUi.getState().go("logs");
    requestAnimationFrame(() => requestAnimationFrame(() => {
      document.getElementById("cli-settings")?.scrollIntoView({ block: "center" });
    }));
  }

  async function send() {
    const content = draft.trim();
    if (!content || !current || pending) return;
    const history = provider.current === current.id ? messages : [];
    provider.current = current.id;
    const question: ChatMessage = { role: "user", content };
    setMessages([...history, question]);
    setDraft("");
    setPending(true);
    setFailed(false);
    try {
      const reply = await ipc.chatWithAi({
        analyzerId: current.id, message: content, contextSummary: screenSummary(cache),
        history: history.slice(-6), locale,
      });
      setMessages([...history, question, { role: "assistant", content: reply.content }]);
    } catch {
      setMessages(history);
      setDraft(content);
      setFailed(true);
    } finally {
      setPending(false);
    }
  }

  return (
    <dialog
      ref={dialog}
      id="ai-chat"
      aria-labelledby="chat-title"
      onCancel={(event) => { event.preventDefault(); onClose(); }}
      onKeyDown={(event) => { if (event.key === "Escape") { event.preventDefault(); onClose(); } }}
      className="fixed inset-y-0 right-0 left-auto m-0 h-full max-h-full w-(--chat-width) max-w-full shrink-0 flex-col border-l border-line bg-white text-ink open:flex lg:static"
    >
      <header className="shrink-0 border-b border-line px-4 py-3">
        <div className="flex items-center gap-2">
          <MessageSquareLock size={20} aria-hidden="true" />
          <h2 id="chat-title" className="flex-1 font-bold">{t("chat.title")}</h2>
          <Button variant="quiet" aria-label={t("common.close")} onClick={onClose}>
            <X size={18} aria-hidden="true" />
          </Button>
        </div>
        <div className="flex flex-wrap items-center justify-between gap-x-2">
          <span className="text-(length:--font-size-body-sm) text-ink-soft">
            {current ? <AnalyzerName id={current.id} /> : t(analyzers.isPending ? "common.loading" : "chat.setup")}
          </span>
          <Button variant="quiet" className="underline" onClick={settings}>{t("settings.title")}</Button>
        </div>
      </header>
      <div ref={log} className="min-h-0 flex-1 space-y-4 overflow-y-auto p-4">
        <p className="text-(length:--font-size-body-sm) text-ink-soft">{t("chat.notice")}</p>
        <div role="log" aria-label={t("chat.title")} className="space-y-3">
          {messages.map(({ role, content }, index) => (
            <div key={index} className={`rounded-(--radius-card) p-3 ${role === "user" ? "ml-5 bg-ink text-white" : "mr-5 bg-hanji"}`}>
              <SafeTextView text={content} className="wrap-anywhere whitespace-pre-wrap" />
            </div>
          ))}
          {pending && <p role="status">{t("common.loading")}</p>}
        </div>
        {!messages.length && current && (
          <div className="flex flex-col items-start gap-2">
            {(["chat.risk", "chat.check"] as const).map((key) => (
              <Button key={key} className="text-left" onClick={() => { setDraft(t(key)); input.current?.focus(); }}>{t(key)}</Button>
            ))}
          </div>
        )}
      </div>
      <form
        className="shrink-0 space-y-2 border-t border-line p-4"
        onSubmit={(event) => { event.preventDefault(); void send(); }}
      >
        {failed && <p role="alert" className="text-block-deep">{t("common.action_failed")}</p>}
        <textarea
          ref={input}
          className="field block resize-none" rows={2} maxLength={2000}
          aria-label={t("chat.input")} placeholder={t("chat.input")}
          value={draft} disabled={pending || !current} onChange={(event) => setDraft(event.target.value)}
        />
        <div className="flex flex-wrap justify-between gap-2">
          <Button variant="quiet" disabled={pending} onClick={() => { setMessages([]); setDraft(""); setFailed(false); }}>
            <Trash2 size={16} aria-hidden="true" />{t("chat.clear")}
          </Button>
          <Button type="submit" variant="primary" busy={pending} disabled={!current || !draft.trim()}>
            <Send size={16} aria-hidden="true" />{t("chat.send")}
          </Button>
        </div>
      </form>
      <footer className="shrink-0 bg-ink px-3 py-2 text-center text-(length:--font-size-caption) text-hanji md:hidden">
        © 2026 blueshadow62 · Munjigi
      </footer>
    </dialog>
  );
}
