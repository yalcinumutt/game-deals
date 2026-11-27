import { QueryClient } from "@tanstack/react-query";
import { createRouter, stringifySearchWith } from "@tanstack/react-router";
import { setupRouterSsrQueryIntegration } from "@tanstack/react-router-ssr-query";
import { ErrorView, NotFoundView } from "./components/states";
import { routeTree } from "./routeTree.gen";

// The router quotes a string when this parser accepts it. Never quote.
const noQuoting = (): never => {
  throw new Error("plain string");
};

// One QueryClient per router: Start creates a router for every SSR request.
export function getRouter() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { staleTime: 5 * 60 * 1000, retry: false } },
  });

  const router = createRouter({
    routeTree,
    context: { queryClient },
    defaultPreload: "intent",
    defaultPreloadStaleTime: 0,
    scrollRestoration: true,
    // Keep strings readable in URLs (`stores=1`, not `stores=%221%22`). Route validators coerce values.
    stringifySearch: stringifySearchWith(JSON.stringify, noQuoting),
    defaultErrorComponent: ErrorView,
    defaultNotFoundComponent: NotFoundView,
  });

  setupRouterSsrQueryIntegration({ router, queryClient });
  return router;
}

declare module "@tanstack/react-router" {
  interface Register {
    router: ReturnType<typeof getRouter>;
  }
}
