import type { QueryClient } from "@tanstack/react-query";
import {
  createRootRouteWithContext,
  HeadContent,
  Link,
  Outlet,
  Scripts,
  useNavigate,
  useRouterState,
} from "@tanstack/react-router";
import { type FormEvent, type ReactNode } from "react";
import "@fontsource/big-shoulders-display/700";
import "@fontsource/big-shoulders-display/900";
import "@fontsource-variable/hanken-grotesk";
import "~/styles.css";

export const Route = createRootRouteWithContext<{ queryClient: QueryClient }>()({
  head: () => ({
    meta: [
      { charSet: "utf-8" },
      { name: "viewport", content: "width=device-width, initial-scale=1" },
      { title: "Game Deals" },
      {
        name: "description",
        content: "Compare PC game prices across stores and get an email when a game drops below your price.",
      },
    ],
    links: [
      {
        rel: "icon",
        href: "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 32 32'%3E%3Cpath d='M8 4h20v24H8L2 16z' fill='%23FFD60A'/%3E%3Ccircle cx='9' cy='16' r='2.4' fill='%2312195C'/%3E%3C/svg%3E",
      },
    ],
  }),
  component: RootComponent,
});

function RootComponent() {
  return (
    <RootDocument>
      <Header />
      <main id="main" className="page">
        <Outlet />
      </main>
      <footer className="footer">
        <p>
          Prices come from <a href="https://www.cheapshark.com">CheapShark</a>, in US dollars. Deal links go
          through CheapShark and may update hourly.
        </p>
      </footer>
    </RootDocument>
  );
}

function RootDocument({ children }: { children: ReactNode }) {
  return (
    <html lang="en">
      <head>
        <HeadContent />
      </head>
      <body>
        <a className="skip" href="#main">
          Skip to deals
        </a>
        {children}
        <Scripts />
      </body>
    </html>
  );
}

function Header() {
  const navigate = useNavigate();
  const loading = useRouterState({ select: (s) => s.isLoading });

  function onSearch(e: FormEvent<HTMLFormElement>) {
    e.preventDefault();
    const q = String(new FormData(e.currentTarget).get("q") ?? "").trim();
    if (q) navigate({ to: "/search", search: { q } });
  }

  return (
    <header className="topbar">
      <div className="topbar-in">
        <Link to="/" className="brand">
          <svg viewBox="0 0 32 32" width="26" height="26" aria-hidden>
            <path d="M8 4h20v24H8L2 16z" fill="var(--sticker)" />
            <circle cx="9" cy="16" r="2.4" fill="var(--ink)" />
          </svg>
          Game Deals
        </Link>
        <nav className="nav" aria-label="Main">
          <Link to="/" activeOptions={{ exact: true }} activeProps={{ "aria-current": "page" }}>
            Deals
          </Link>
          <Link to="/alerts" activeProps={{ "aria-current": "page" }}>
            Price alerts
          </Link>
        </nav>
        <form className="search" role="search" onSubmit={onSearch}>
          <label className="sr" htmlFor="q">
            Search games
          </label>
          <input id="q" name="q" type="search" placeholder="Search for a game" autoComplete="off" />
          <button className="btn btn-quiet" type="submit">
            Search
          </button>
        </form>
      </div>
      <div className="progress" data-active={loading} aria-hidden />
    </header>
  );
}
