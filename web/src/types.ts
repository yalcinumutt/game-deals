export interface LiveDeal {
  dealId: string;
  storeId: number;
  gameId: number;
  title: string;
  thumbnail: string;
  salePrice: number;
  normalPrice: number;
  savings: number;
  isOnSale: boolean;
  dealRating: number;
  metacriticScore: number | null;
  steamRatingText: string | null;
  steamRatingPercent: number | null;
  redirectUrl: string;
}

export interface LiveDealPage {
  items: LiveDeal[];
  pageNumber: number;
  pageSize: number;
  totalPages: number | null;
}

export interface Store {
  storeId: number;
  name: string;
  isActive: boolean;
  images: { banner: string; logo: string; icon: string };
}

export interface GameSummary {
  gameId: number;
  title: string;
  thumbnail: string;
  cheapestPrice: number;
  cheapestDealRedirectUrl: string;
}

export interface GameStoreDeal {
  dealId: string;
  storeId: number;
  price: number;
  retailPrice: number;
  savings: number;
  redirectUrl: string;
}

export interface GameDetails {
  gameId: number;
  title: string;
  thumbnail: string;
  cheapestPriceEver: { price: number; date: number | null } | null;
  deals: GameStoreDeal[];
}

export interface Alert {
  gameId: number;
  game: string;
  price: number;
}

/** Filters as the Rust API understands them. */
export interface DealsParams {
  storeId?: string;
  upperPrice?: number;
  metacritic?: number;
  sortBy?: string;
  onSale?: boolean;
  pageNumber: number;
  pageSize: number;
}
