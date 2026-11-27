import type { Store } from "~/types";

export const SORTS = {
  best: { label: "Best deals", sortBy: "DealRating" },
  discount: { label: "Biggest discount", sortBy: "Savings" },
  price: { label: "Lowest price", sortBy: "Price" },
  metacritic: { label: "Metacritic score", sortBy: "Metacritic" },
  newest: { label: "Newest releases", sortBy: "Release" },
  recent: { label: "Recently updated", sortBy: "Recent" },
  title: { label: "Title A to Z", sortBy: "Title" },
} as const;
export type SortKey = keyof typeof SORTS;
export const isSortKey = (v: unknown): v is SortKey => typeof v === "string" && v in SORTS;

export interface DealFilters {
  stores?: string;
  max?: number;
  mc?: number;
  sort?: SortKey;
  onSale?: boolean;
}

const MAX_PRICES = [5, 10, 15, 20, 30];
const MIN_SCORES = [60, 70, 80, 90];

export function Filters({
  value,
  stores,
  onChange,
}: {
  value: DealFilters;
  stores: Store[];
  onChange: (patch: Partial<DealFilters>) => void;
}) {
  const selected = new Set((value.stores ?? "").split(",").filter(Boolean));

  function toggleStore(id: string) {
    const next = new Set(selected);
    if (!next.delete(id)) next.add(id);
    onChange({ stores: next.size ? [...next].sort((a, b) => +a - +b).join(",") : undefined });
  }

  return (
    <form className="filters" onSubmit={(e) => e.preventDefault()}>
      <label className="field">
        <span>Sort by</span>
        <select value={value.sort ?? "best"} onChange={(e) => onChange({ sort: e.target.value as SortKey })}>
          {Object.entries(SORTS).map(([key, { label }]) => (
            <option key={key} value={key}>
              {label}
            </option>
          ))}
        </select>
      </label>

      <label className="field">
        <span>Price up to</span>
        <select
          value={value.max ?? 50}
          onChange={(e) => onChange({ max: +e.target.value >= 50 ? undefined : +e.target.value })}
        >
          <option value={50}>Any price</option>
          {MAX_PRICES.map((p) => (
            <option key={p} value={p}>
              ${p}
            </option>
          ))}
        </select>
      </label>

      <label className="field">
        <span>Metacritic score</span>
        <select value={value.mc ?? 0} onChange={(e) => onChange({ mc: +e.target.value || undefined })}>
          <option value={0}>Any score</option>
          {MIN_SCORES.map((s) => (
            <option key={s} value={s}>
              {s} or higher
            </option>
          ))}
        </select>
      </label>

      <label className="check">
        <input
          type="checkbox"
          checked={value.onSale !== false}
          onChange={(e) => onChange({ onSale: e.target.checked ? undefined : false })}
        />
        <span>Only games on sale</span>
      </label>

      <fieldset className="stores">
        <legend>Stores</legend>
        {stores
          .filter((s) => s.isActive)
          .map((s) => (
            <label className="check" key={s.storeId}>
              <input
                type="checkbox"
                checked={selected.has(String(s.storeId))}
                onChange={() => toggleStore(String(s.storeId))}
              />
              <img src={s.images.icon} alt="" width={16} height={16} />
              <span>{s.name}</span>
            </label>
          ))}
        <p className="hint">{selected.size ? `${selected.size} selected` : "All stores"}</p>
      </fieldset>
    </form>
  );
}
