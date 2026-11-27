import { useQuery } from "@tanstack/react-query";
import { createFileRoute, Link } from "@tanstack/react-router";
import { DealRow } from "~/components/DealRow";
import { type DealFilters, Filters, isSortKey, SORTS } from "~/components/Filters";
import { Empty } from "~/components/states";
import { asNumber } from "~/format";
import { dealsQuery, storesQuery } from "~/queries";
import type { DealsParams } from "~/types";

const PAGE_SIZE = 20;

type Search = DealFilters & { page?: number };

function toParams(s: Search): DealsParams {
  const sortBy = SORTS[s.sort ?? "best"].sortBy;
  return {
    storeId: s.stores,
    upperPrice: s.max,
    metacritic: s.mc,
    sortBy: sortBy === "DealRating" ? undefined : sortBy,
    onSale: s.onSale === false ? undefined : true,
    pageNumber: Math.max((s.page ?? 1) - 1, 0),
    pageSize: PAGE_SIZE,
  };
}

export const Route = createFileRoute("/")({
  validateSearch: (raw: Record<string, unknown>): Search => ({
    stores: raw.stores === undefined ? undefined : String(raw.stores),
    max: asNumber(raw.max),
    mc: asNumber(raw.mc),
    sort: isSortKey(raw.sort) ? raw.sort : undefined,
    onSale: raw.onSale === false || raw.onSale === "false" ? false : undefined,
    page: asNumber(raw.page),
  }),
  loaderDeps: ({ search }) => search,
  loader: async ({ context, deps }) => {
    await Promise.all([
      context.queryClient.ensureQueryData(storesQuery),
      context.queryClient.ensureQueryData(dealsQuery(toParams(deps))),
    ]);
  },
  head: () => ({ meta: [{ title: "Game deals · Game Deals" }] }),
  component: Deals,
});

function Deals() {
  const search = Route.useSearch();
  const navigate = Route.useNavigate();
  const stores = useQuery(storesQuery);
  const deals = useQuery(dealsQuery(toParams(search)));

  const page = search.page ?? 1;
  const totalPages = deals.data?.totalPages ?? null;
  const byId = new Map((stores.data ?? []).map((s) => [s.storeId, s]));
  const active = [search.stores, search.max, search.mc, search.sort, search.onSale === false].filter(Boolean).length;

  return (
    <div className="split">
      <aside className="rail" aria-label="Filters">
        <details className="rail-fold">
          <summary>Filters{active ? ` (${active} on)` : ""}</summary>
          <Filters
            value={search}
            stores={stores.data ?? []}
            onChange={(patch) => navigate({ search: (prev) => ({ ...prev, ...patch, page: undefined }) })}
          />
        </details>
      </aside>

      <section aria-labelledby="deals-h">
        <div className="section-head">
          <h1 id="deals-h">Game deals</h1>
          <p className="hint">
            Page {page}
            {totalPages ? ` of ${totalPages.toLocaleString("en-US")}` : ""}
          </p>
        </div>

        {deals.data?.items.length ? (
          <ol className="list">
            {deals.data.items.map((deal, i) => (
              <DealRow key={deal.dealId} deal={deal} store={byId.get(deal.storeId)} index={i} />
            ))}
          </ol>
        ) : (
          <Empty title="No deals match these filters">Try a higher price limit or fewer stores.</Empty>
        )}

        <nav className="pager" aria-label="Pages">
          <Link
            to="/"
            search={(prev) => ({ ...prev, page: page > 2 ? page - 1 : undefined })}
            className="btn btn-quiet"
            disabled={page <= 1}
          >
            Previous
          </Link>
          <Link
            to="/"
            search={(prev) => ({ ...prev, page: page + 1 })}
            className="btn btn-quiet"
            disabled={(deals.data?.items.length ?? 0) < PAGE_SIZE || (totalPages !== null && page >= totalPages)}
          >
            Next
          </Link>
        </nav>
      </section>
    </div>
  );
}
