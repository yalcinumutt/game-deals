import { useMutation } from "@tanstack/react-query";
import { createFileRoute } from "@tanstack/react-router";
import { type FormEvent, useState } from "react";
import { money } from "~/format";
import { listAlerts, requestAlertsLink } from "~/server/fns";

export const Route = createFileRoute("/alerts")({
  head: () => ({ meta: [{ title: "Price alerts · Game Deals" }] }),
  component: Alerts,
});

function Alerts() {
  const [email, setEmail] = useState("");
  const [key, setKey] = useState("");

  const link = useMutation({ mutationFn: () => requestAlertsLink({ data: email.trim() }) });
  const list = useMutation({ mutationFn: () => listAlerts({ data: key.trim() }) });

  const submit = (fn: () => void) => (e: FormEvent) => {
    e.preventDefault();
    fn();
  };

  return (
    <div className="stack">
      <h1>Price alerts</h1>
      <p className="lead">
        Set an alert on any game page. CheapShark emails you when a store reaches your price, and you manage
        alerts from a link it sends you.
      </p>

      <section aria-labelledby="link-h">
        <h2 id="link-h">Get a link to manage your alerts</h2>
        <form className="inline-form" onSubmit={submit(() => link.mutate())}>
          <label className="field">
            <span>Email</span>
            <input type="email" required value={email} onChange={(e) => setEmail(e.target.value)} autoComplete="email" />
          </label>
          <button className="btn" type="submit" disabled={link.isPending}>
            {link.isPending ? "Sending…" : "Email me the link"}
          </button>
        </form>
        <div aria-live="polite">
          {link.isSuccess && <p className="ok">Link sent. Check your inbox for an email from CheapShark.</p>}
          {link.isError && <p className="err">{link.error.message}</p>}
        </div>
      </section>

      <section aria-labelledby="key-h">
        <h2 id="key-h">See your alerts here</h2>
        <p className="hint">Paste the key from the link in that email.</p>
        <form className="inline-form" onSubmit={submit(() => list.mutate())}>
          <label className="field">
            <span>Alerts key</span>
            <input required value={key} onChange={(e) => setKey(e.target.value)} autoComplete="off" spellCheck={false} />
          </label>
          <button className="btn" type="submit" disabled={list.isPending}>
            {list.isPending ? "Loading…" : "Show alerts"}
          </button>
        </form>
        <div aria-live="polite">
          {list.isError && <p className="err">{list.error.message}</p>}
          {list.data &&
            (list.data.length ? (
              <ul className="plain">
                {list.data.map((a) => (
                  <li key={a.gameId}>
                    <span>{a.game}</span>
                    <strong className="num">{money(a.price)}</strong>
                  </li>
                ))}
              </ul>
            ) : (
              <p className="hint">You have no alerts yet.</p>
            ))}
        </div>
      </section>
    </div>
  );
}
