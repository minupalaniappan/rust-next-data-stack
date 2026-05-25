"use client";

import { FormEvent, useState } from "react";
import type { ReactNode } from "react";
import { Activity, Database, RefreshCw, Send, Server } from "lucide-react";
import { useApiUrl, useCreateEvent, useStackStatus } from "@/hooks/use-stack-api";

function Home() {
  const apiUrl = useApiUrl();
  const {
    error,
    health,
    isLoading,
    refresh,
    setError,
    setIsLoading,
    summary,
  } = useStackStatus(apiUrl);
  const { createEvent: submitEvent, lastEvent } = useCreateEvent(
    apiUrl,
    refresh,
  );
  const [message, setMessage] = useState("hello from Next.js");

  async function createEvent(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setIsLoading(true);
    setError(null);

    try {
      await submitEvent(message);
      setMessage("");
    } catch (createError) {
      setError(
        createError instanceof Error
          ? createError.message
          : "failed to create event",
      );
      setIsLoading(false);
    }
  }

  return (
    <main className="min-h-screen bg-[#f6f7f4] text-[#18201d]">
      <section className="mx-auto flex w-full max-w-6xl flex-col gap-8 px-5 py-8 sm:px-8 lg:px-10">
        <header className="flex flex-col gap-4 border-b border-[#d9ded4] pb-6 md:flex-row md:items-end md:justify-between">
          <div>
            <p className="text-sm font-medium uppercase tracking-[0.18em] text-[#607569]">
              Rust + Next.js + Postgres + ClickHouse
            </p>
            <h1 className="mt-3 text-4xl font-semibold tracking-normal text-[#111814] sm:text-5xl">
              Stack prep workbench
            </h1>
          </div>
          <button
            type="button"
            onClick={refresh}
            className="inline-flex h-11 items-center justify-center gap-2 rounded-md bg-[#18201d] px-4 text-sm font-medium text-white transition hover:bg-[#2b3832] disabled:cursor-not-allowed disabled:opacity-60"
            disabled={isLoading}
          >
            <RefreshCw
              className={isLoading ? "h-4 w-4 animate-spin" : "h-4 w-4"}
            />
            Refresh
          </button>
        </header>

        {error ? (
          <div className="rounded-md border border-[#d58a70] bg-[#fff2ec] px-4 py-3 text-sm text-[#783820]">
            {error}
          </div>
        ) : null}

        <div className="grid gap-4 md:grid-cols-3">
          <StatusPanel
            icon={<Server className="h-5 w-5" />}
            label="Backend"
            value={health?.service ?? "waiting"}
          />
          <StatusPanel
            icon={<Database className="h-5 w-5" />}
            label="Postgres events"
            value={summary ? summary.postgres_events.toLocaleString() : "waiting"}
          />
          <StatusPanel
            icon={<Activity className="h-5 w-5" />}
            label="ClickHouse events"
            value={summary ? summary.clickhouse_events.toLocaleString() : "waiting"}
          />
        </div>

        <div className="grid gap-6 lg:grid-cols-[minmax(0,1fr)_360px]">
          <form
            onSubmit={createEvent}
            className="rounded-lg border border-[#d9ded4] bg-white p-5 shadow-sm"
          >
            <label
              htmlFor="message"
              className="text-sm font-medium text-[#415149]"
            >
              Event message
            </label>
            <textarea
              id="message"
              value={message}
              onChange={(event) => setMessage(event.target.value)}
              className="mt-2 min-h-36 w-full resize-y rounded-md border border-[#c7cec3] bg-[#fbfcfa] p-3 text-base outline-none transition focus:border-[#3b6f58] focus:ring-2 focus:ring-[#b7d2c5]"
              placeholder="Record something the backend should store in both databases."
            />
            <div className="mt-4 flex items-center justify-between gap-3">
              <p className="text-sm text-[#607569]">
                Writes to Postgres, then mirrors the event into ClickHouse.
              </p>
              <button
                type="submit"
                className="inline-flex h-11 shrink-0 items-center justify-center gap-2 rounded-md bg-[#2d6b57] px-4 text-sm font-medium text-white transition hover:bg-[#235643] disabled:cursor-not-allowed disabled:opacity-60"
                disabled={isLoading}
              >
                <Send className="h-4 w-4" />
                Send
              </button>
            </div>
          </form>

          <aside className="rounded-lg border border-[#d9ded4] bg-white p-5 shadow-sm">
            <h2 className="text-base font-semibold text-[#18201d]">
              Runtime details
            </h2>
            <dl className="mt-4 space-y-4 text-sm">
              <Detail label="API URL" value={apiUrl} />
              <Detail
                label="Postgres"
                value={shortVersion(health?.postgres_version)}
              />
              <Detail
                label="ClickHouse"
                value={health?.clickhouse_version ?? "waiting"}
              />
              <Detail
                label="Last event"
                value={lastEvent ? `#${lastEvent.id}: ${lastEvent.message}` : "none yet"}
              />
            </dl>
          </aside>
        </div>
      </section>
    </main>
  );
}

function StatusPanel({
  icon,
  label,
  value,
}: {
  icon: ReactNode;
  label: string;
  value: string;
}) {
  return (
    <div className="rounded-lg border border-[#d9ded4] bg-white p-5 shadow-sm">
      <div className="flex items-center gap-3 text-[#2d6b57]">
        {icon}
        <span className="text-sm font-medium text-[#607569]">{label}</span>
      </div>
      <p className="mt-3 break-words text-2xl font-semibold tracking-normal">
        {value}
      </p>
    </div>
  );
}

function Detail({ label, value }: { label: string; value: string }) {
  return (
    <div>
      <dt className="font-medium text-[#607569]">{label}</dt>
      <dd className="mt-1 break-words text-[#18201d]">{value}</dd>
    </div>
  );
}

function shortVersion(version?: string) {
  if (!version) {
    return "waiting";
  }

  return version.split(" on ")[0] ?? version;
}

export default Home;
