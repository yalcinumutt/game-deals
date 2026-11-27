import { type ErrorComponentProps, Link, useRouter } from "@tanstack/react-router";

export function ErrorView({ error, reset }: ErrorComponentProps) {
  const router = useRouter();
  return (
    <section className="notice" role="alert">
      <h1>Couldn't load this page</h1>
      <p>{error instanceof Error ? error.message : "Something went wrong."}</p>
      <button
        className="btn"
        type="button"
        onClick={() => {
          reset();
          router.invalidate();
        }}
      >
        Try again
      </button>
    </section>
  );
}

export function NotFoundView() {
  return (
    <section className="notice">
      <h1>Page not found</h1>
      <p>That link doesn't lead anywhere.</p>
      <Link to="/" className="btn">
        Browse deals
      </Link>
    </section>
  );
}

export function Empty({ title, children }: { title: string; children?: React.ReactNode }) {
  return (
    <section className="notice">
      <h2>{title}</h2>
      {children && <p>{children}</p>}
    </section>
  );
}
