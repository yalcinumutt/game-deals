import { createServerFn } from "@tanstack/react-start";
import type {
  Alert,
  DealsParams,
  GameDetails,
  GameSummary,
  LiveDealPage,
  Store,
} from "~/types";
import { backend } from "./backend";

function query(params: Record<string, string | number | boolean | undefined>) {
  const qs = new URLSearchParams();
  for (const [key, value] of Object.entries(params)) {
    if (value !== undefined && value !== "") qs.set(key, String(value));
  }
  return qs.toString();
}

export const getDeals = createServerFn({ method: "GET" })
  .validator((params: DealsParams) => params)
  .handler(({ data }) => backend<LiveDealPage>(`/deals/live?${query({ ...data })}`));

export const getStores = createServerFn({ method: "GET" }).handler(() =>
  backend<Store[]>("/stores"),
);

export const getGame = createServerFn({ method: "GET" })
  .validator((gameId: number) => gameId)
  .handler(({ data }) => backend<GameDetails>(`/games/${data}`));

export const searchGames = createServerFn({ method: "GET" })
  .validator((title: string) => title)
  .handler(({ data }) => backend<GameSummary[]>(`/games?${query({ title: data, limit: 40 })}`));

export const saveAlert = createServerFn({ method: "POST" })
  .validator((alert: { email: string; gameId: number; price: number }) => alert)
  .handler(({ data }) => backend<void>("/alerts", { method: "PUT", json: data }));

export const requestAlertsLink = createServerFn({ method: "POST" })
  .validator((email: string) => email)
  .handler(({ data }) => backend<void>("/alerts/manage", { method: "POST", json: { email: data } }));

export const listAlerts = createServerFn({ method: "POST" })
  .validator((key: string) => key)
  .handler(({ data }) => backend<Alert[]>("/alerts", { headers: { "x-alerts-key": data } }));
