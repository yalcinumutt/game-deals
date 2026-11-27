import { useMutation, useQuery } from "@tanstack/react-query";
import { createFileRoute, notFound } from "@tanstack/react-router";
import { type FormEvent, useState } from "react";
import { StoreName } from "~/components/DealRow";
import { day, money, percent } from "~/format";
import { gameQuery, storesQuery } from "~/queries";
import { saveAlert } from "~/server/fns";

export const Route = createFileRoute("/games/$gameId")({
  loader: async ({ context, params }) => {
    const id = Number(params.gameId);
    if (!Number.isInteger(id) || id <= 0) throw notFound();
    const [game] = await Promise.all([
      context.queryClient.ensureQueryData(gameQuery(id)),
      context.queryClient.ensureQueryData(storesQuery),
    ]);
    return { title: game.title };
  },
  head: ({ loaderData }) => ({
    meta: [{ title: `${loaderData?.title ?? "Game"} prices · Game Deals` }],
  }),
  component: Game,
});

function Game() {
  const { gameId } = Route.useParams();
  const { data: game } = useQuery(gameQuery(Number(gameId)));
  const { data: stores } = useQuery(storesQuery);
  if (!game) return null;

  const byId = new Map((stores ?? []).map((s) => [s.storeId, s]));
  const deals = [...game.deals].sort((a, b) => a.price - b.price);
  const best = deals[0];
  const ever = game.cheapestPriceEver;
  const atLow = best && ever && best.price <= ever.price + 0.005;

  return (
    <article className="game">
      <header className="game-head">
        <img src={game.thumbnail} alt="" className="game-art" width={231} height={87} />
        <div>
          <h1>{game.title}</h1>
          {best && (
            <p className="lead">
              Cheapest now: <strong className="num">{money(best.price)}</strong>
              {byId.get(best.storeId) ? ` at ${byId.get(best.storeId)?.name}` : ""}
            </p>
          )}
          {ever && (
            <p className={atLow ? "low is-now" : "low"}>
              {atLow
                ? "This is the lowest price we've seen for this game."
                : `Lowest price ever: ${money(ever.price)}${ever.date ? `, on ${day(ever.date)}` : ""}.`}
            </p>
          )}
        </div>
      </header>

      <section aria-labelledby="stores-h">
        <h2 id="stores-h">Prices by store</h2>
        <table className="prices">
          <thead>
            <tr>
              <th scope="col">Store</th>
              <th scope="col" className="r">
                Price
              </th>
              <th scope="col" className="r">
                Discount
              </th>
              <th scope="col">
                <span className="sr">Buy</span>
              </th>
            </tr>
          </thead>
          <tbody>
            {deals.map((d, i) => (
              <tr key={d.dealId} className={i === 0 ? "best" : undefined}>
                <th scope="row">
                  <StoreName store={byId.get(d.storeId)} />
                </th>
                <td className="r num">
                  {money(d.price)}
                  {d.savings >= 1 && <s>{money(d.retailPrice)}</s>}
                </td>
                <td className="r">{d.savings >= 1 ? <span className="tag">{percent(d.savings)}</span> : "None"}</td>
                <td className="r">
                  <a className="btn" href={d.redirectUrl} target="_blank" rel="noopener noreferrer">
                    Get deal
                  </a>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </section>

      <AlertForm gameId={game.gameId} lowest={best?.price} />
    </article>
  );
}

function AlertForm({ gameId, lowest }: { gameId: number; lowest?: number }) {
  const suggested = lowest ? Math.max(0.99, Math.floor(lowest * 0.8 * 100) / 100) : 5;
  const [email, setEmail] = useState("");
  const [price, setPrice] = useState(suggested.toFixed(2));

  const mutation = useMutation({
    mutationFn: () => saveAlert({ data: { email: email.trim(), gameId, price: Number(price) } }),
  });

  function onSubmit(e: FormEvent) {
    e.preventDefault();
    mutation.mutate();
  }

  return (
    <section aria-labelledby="alert-h" className="alert-box">
      <h2 id="alert-h">Get an email when the price drops</h2>
      <p className="hint">
        You'll hear when any store reaches your price. Your email goes to CheapShark, which sends the alerts.
      </p>
      <form className="inline-form" onSubmit={onSubmit}>
        <label className="field">
          <span>Email</span>
          <input type="email" required value={email} onChange={(e) => setEmail(e.target.value)} autoComplete="email" />
        </label>
        <label className="field">
          <span>Alert me at or below (USD)</span>
          <input
            type="number"
            required
            min="0.01"
            step="0.01"
            inputMode="decimal"
            value={price}
            onChange={(e) => setPrice(e.target.value)}
          />
        </label>
        <button className="btn" type="submit" disabled={mutation.isPending}>
          {mutation.isPending ? "Saving…" : "Save alert"}
        </button>
      </form>
      <div aria-live="polite">
        {mutation.isSuccess && (
          <p className="ok">
            Alert saved. You'll get an email when this game reaches {money(Number(price))}.
          </p>
        )}
        {mutation.isError && <p className="err">{mutation.error.message}</p>}
      </div>
    </section>
  );
}
