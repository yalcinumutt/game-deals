import { Link } from "@tanstack/react-router";
import type { CSSProperties } from "react";
import { money, percent } from "~/format";
import type { LiveDeal, Store } from "~/types";

export function StoreName({ store }: { store?: Store }) {
  if (!store) return null;
  return (
    <span className="store">
      <img src={store.images.icon} alt="" width={16} height={16} loading="lazy" />
      {store.name}
    </span>
  );
}

export function DealRow({ deal, store, index }: { deal: LiveDeal; store?: Store; index: number }) {
  const gameId = String(deal.gameId);
  const discounted = deal.isOnSale && deal.savings >= 1;

  return (
    <li className="deal" style={{ "--i": index } as CSSProperties}>
      <Link to="/games/$gameId" params={{ gameId }} className="deal-art" tabIndex={-1} aria-hidden>
        <img src={deal.thumbnail} alt="" width={231} height={87} loading="lazy" />
      </Link>

      <div className="deal-main">
        <h3 className="deal-title">
          <Link to="/games/$gameId" params={{ gameId }}>
            {deal.title}
          </Link>
        </h3>
        <p className="deal-meta">
          <StoreName store={store} />
          {deal.steamRatingText && (
            <span>
              Steam: {deal.steamRatingText}
              {deal.steamRatingPercent ? ` (${deal.steamRatingPercent}%)` : ""}
            </span>
          )}
          {deal.metacriticScore ? <span>Metacritic {deal.metacriticScore}</span> : null}
        </p>
      </div>

      <div className="deal-buy">
        {discounted && <span className="tag">{percent(deal.savings)}</span>}
        <p className="price">
          <strong>{money(deal.salePrice)}</strong>
          {discounted && <s aria-label={`regular price ${money(deal.normalPrice)}`}>{money(deal.normalPrice)}</s>}
        </p>
        <a className="btn" href={deal.redirectUrl} target="_blank" rel="noopener noreferrer">
          Get deal<span className="sr"> for {deal.title}</span>
        </a>
      </div>
    </li>
  );
}
