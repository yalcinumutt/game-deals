import { useQuery } from "@tanstack/react-query";
import { createFileRoute, Link } from "@tanstack/react-router";
import { Empty } from "~/components/states";
import { money } from "~/format";
import { searchQuery } from "~/queries";

export const Route = createFileRoute("/search")({
  validateSearch: (raw: Record<string, unknown>) => ({
    q: raw.q == null ? "" : String(raw.q).trim(),
  }),
  loaderDeps: ({ search }) => ({ q: search.q }),
  loader: async ({ context, deps }) => {
    if (deps.q) await context.queryClient.ensureQueryData(searchQuery(deps.q));
  },
  head: ({ match }) => ({
    meta: [{ title: `${match.search.q ? `“${match.search.q}”` : "Search"} · Game Deals` }],
  }),
  component: Search,
});

function Search() {
  const { q } = Route.useSearch();
  const { data } = useQuery({ ...searchQuery(q), enabled: q.length > 0 });

  if (!q) return <Empty title="Search for a game">Type a title in the search box above.</Empty>;

  return (
    <section aria-labelledby="search-h">
      <div className="section-head">
        <h1 id="search-h">Results for “{q}”</h1>
        {data && <p className="hint">{data.length} games</p>}
      </div>
      {data?.length ? (
        <ol className="list">
          {data.map((g) => (
            <li className="deal" key={g.gameId}>
              <Link to="/games/$gameId" params={{ gameId: String(g.gameId) }} className="deal-art" tabIndex={-1} aria-hidden>
                <img src={g.thumbnail} alt="" width={231} height={87} loading="lazy" />
              </Link>
              <div className="deal-main">
                <h3 className="deal-title">
                  <Link to="/games/$gameId" params={{ gameId: String(g.gameId) }}>
                    {g.title}
                  </Link>
                </h3>
              </div>
              <div className="deal-buy">
                <p className="price">
                  <span className="from">from</span>
                  <strong>{money(g.cheapestPrice)}</strong>
                </p>
                <Link to="/games/$gameId" params={{ gameId: String(g.gameId) }} className="btn">
                  Compare prices<span className="sr"> for {g.title}</span>
                </Link>
              </div>
            </li>
          ))}
        </ol>
      ) : (
        <Empty title={`No games found for “${q}”`}>Check the spelling or try a shorter title.</Empty>
      )}
    </section>
  );
}
