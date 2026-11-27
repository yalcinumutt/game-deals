import { keepPreviousData, queryOptions } from "@tanstack/react-query";
import { getDeals, getGame, getStores, searchGames } from "~/server/fns";
import type { DealsParams } from "~/types";

export const storesQuery = queryOptions({
  queryKey: ["stores"],
  queryFn: () => getStores(),
  staleTime: 60 * 60 * 1000,
});

export const dealsQuery = (params: DealsParams) =>
  queryOptions({
    queryKey: ["deals", params],
    queryFn: () => getDeals({ data: params }),
    placeholderData: keepPreviousData,
  });

export const gameQuery = (gameId: number) =>
  queryOptions({
    queryKey: ["game", gameId],
    queryFn: () => getGame({ data: gameId }),
  });

export const searchQuery = (title: string) =>
  queryOptions({
    queryKey: ["search", title],
    queryFn: () => searchGames({ data: title }),
  });
