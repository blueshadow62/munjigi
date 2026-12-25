import { create } from "zustand";

export type View = "home" | "assets" | "incidents" | "logs";

export interface Toast {
  id: number;
  tone: "info" | "error";
  message: string;
  /** 백엔드 오류 원문이나 파일 경로. 신뢰할 수 없는 값이므로 SafeTextView로 그린다. */
  detail?: string;
}

interface UiState {
  view: View;
  assetId: string | null;
  incidentId: string | null;
  toast: Toast | null;
  go: (view: View) => void;
  openAsset: (id: string | null) => void;
  openIncident: (id: string | null) => void;
  notify: (toast: Omit<Toast, "id">) => void;
  dismissToast: () => void;
}

export const useUi = create<UiState>((set) => ({
  view: "home",
  assetId: null,
  incidentId: null,
  toast: null,
  go: (view) => set({ view, assetId: null, incidentId: null }),
  openAsset: (assetId) => set({ view: "assets", assetId }),
  openIncident: (incidentId) => set({ view: "incidents", incidentId }),
  notify: (toast) => set({ toast: { ...toast, id: Date.now() } }),
  dismissToast: () => set({ toast: null }),
}));
