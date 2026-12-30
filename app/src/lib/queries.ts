import { QueryClient, useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import type { AssetSummary, IncidentResolution, PolicySnapshot } from "../bindings";
import { isMessageKey, useI18n, type MessageKey } from "./i18n";
import { errorText, ipc } from "./ipc";
import { useUi } from "./store";

export const queryClient = new QueryClient({
  defaultOptions: {
    // 기본값(online)은 인터넷이 끊기면 요청을 멈춘다. 백엔드는 이 PC 안에 있으므로 항상 요청한다.
    queries: { networkMode: "always", retry: false, staleTime: 5_000 },
    mutations: { networkMode: "always" },
  },
});

// 백엔드가 아직 변경 알림(event)을 보내지 않아 주기적으로 다시 읽는다.
const POLL_MS = 60_000;

export const useOverview = () =>
  useQuery({ queryKey: ["overview"], queryFn: ipc.getOverview, refetchInterval: POLL_MS });
export const useAssets = () => useQuery({ queryKey: ["assets"], queryFn: ipc.listAssets });
export const useAsset = (id: string) =>
  useQuery({ queryKey: ["asset", id], queryFn: () => ipc.getAsset(id) });
export const useIncidents = () =>
  useQuery({ queryKey: ["incidents"], queryFn: ipc.listIncidents, refetchInterval: POLL_MS });
export const useIncident = (id: string) =>
  useQuery({ queryKey: ["incident", id], queryFn: () => ipc.getIncident(id) });
export const usePolicy = () => useQuery({ queryKey: ["policy"], queryFn: ipc.getPolicy });
// 창 복귀 시 재점검은 카드가 debounce를 두고 직접 한다.
export const usePcPosture = () =>
  useQuery({ queryKey: ["posture"], queryFn: ipc.getPcPosture, refetchOnWindowFocus: false });
export const useQuarantined = () =>
  useQuery({ queryKey: ["quarantined"], queryFn: ipc.listQuarantined });
// 조회할 때마다 AI CLI를 세 번 실행하므로 자주 다시 읽지 않는다.
export const useAiAnalyzers = () =>
  useQuery({
    queryKey: ["analyzers"],
    queryFn: ipc.listAiAnalyzers,
    staleTime: 10 * 60_000,
    refetchOnWindowFocus: false,
  });

// 설정 파일을 읽는 작업이라 사용자가 단추를 누를 때에 한해 실행한다(enabled: false).
const exposedSecrets = { queryKey: ["secrets"], queryFn: ipc.scanExposedSecrets };
export const useExposedSecrets = () => useQuery({ ...exposedSecrets, enabled: false });
export const useAtrRuleCount = () =>
  useQuery({ queryKey: ["atr-rules"], queryFn: ipc.getAtrRuleCount, staleTime: Infinity });

function useAction<V, R>(
  run: (variables: V) => Promise<R>,
  success: MessageKey | ((result: R) => { key: MessageKey; detail?: string }),
  onDone?: (client: QueryClient, variables: V) => void,
) {
  const client = useQueryClient();
  const notify = useUi((state) => state.notify);
  const { t } = useI18n();
  return useMutation({
    mutationFn: run,
    onSuccess: (result, variables) => {
      onDone?.(client, variables);
      const { key, detail } =
        typeof success === "string" ? { key: success, detail: undefined } : success(result);
      notify({ tone: "info", message: t(key), detail });
    },
    onError: (error) => {
      const detail = errorText(error);
      const known = `error.${detail}`;
      notify({
        tone: "error",
        message: t(isMessageKey(known) ? known : "common.action_failed"),
        detail,
      });
    },
    onSettled: () =>
      client.invalidateQueries({ predicate: (query) => query.queryKey[0] !== "analyzers" }),
  });
}

export const useResolveIncident = () =>
  useAction(
    (v: { id: string; contentHash: string; resolution: IncidentResolution }) =>
      ipc.resolveIncident(v.id, v.contentHash, v.resolution),
    "resolve.done",
  );

export const usePatchPolicy = () =>
  useAction(
    (patch: Partial<Pick<PolicySnapshot, "locale" | "strictMode" | "pausedUntil">>) =>
      ipc.patchPolicy(patch),
    "settings.saved",
  );

export const useInstallHook = () =>
  useAction(ipc.installAgentHook, (path) => ({ key: "coverage.connect_done", detail: path }));

export const useUninstallHook = () =>
  useAction(ipc.uninstallAgentHook, (removed) => ({
    key: removed ? "coverage.disconnect_done" : "coverage.disconnect_none",
  }));

/** 목록을 다시 읽기 전에 없어진 항목의 상세를 요청해 오류가 잠깐 보이는 일을 막는다. */
function dropAsset(client: QueryClient, id: string) {
  client.setQueryData<AssetSummary[]>(["assets"], (list) => list?.filter((a) => a.id !== id));
}

export const usePromoteSkill = () =>
  useAction(
    ipc.promoteSkillToGlobal,
    (path) => ({ key: "promote.done", detail: path }),
    (client, { assetId, copyOnly }) => {
      client.setQueryData<AssetSummary[]>(["assets"], (list) => {
        const source = list?.find((item) => item.id === assetId);
        if (!source || !list) return list;
        const id = "shared-agents:skill:" + source.name;
        const global = { ...source, hostAgent: "shared-agents", id };
        return [...list.filter((item) => item.id !== id && (copyOnly || item.id !== assetId)), global];
      });
    },
  );

export const useQuarantineAsset = () =>
  useAction(ipc.quarantineAsset, "manage.quarantine_done", dropAsset);

export const useDeleteAsset = () =>
  useAction(
    ipc.deleteAssetPermanently,
    (deleted) => ({ key: deleted ? "manage.delete_done" : "manage.delete_none" }),
    dropAsset,
  );

export const useRestoreQuarantined = () =>
  useAction(ipc.restoreQuarantined, (path) => ({ key: "quarantine.restore_done", detail: path }));

export const useDeleteQuarantined = () =>
  useAction(ipc.deleteQuarantinedPermanently, (deleted) => ({
    key: deleted ? "manage.delete_done" : "manage.delete_none",
  }));

export const useApproveAsset = () =>
  useAction(
    (v: { assetId: string; contentHash: string }) => ipc.approveAssetHash(v.assetId, v.contentHash),
    "approval.done",
  );

export const useRedactSecrets = () =>
  useAction(
    ipc.redactSecretsInConfig,
    ({ redactedCount }) => ({
      key: redactedCount > 0 ? "secrets.redact_done" : "secrets.redact_none",
    }),
    // enabled: false인 조회는 무효화해도 다시 읽지 않으므로 직접 다시 점검한다.
    (client) => void client.prefetchQuery({ ...exposedSecrets, staleTime: 0 }),
  );
