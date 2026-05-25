"use client";

import { useCallback, useEffect, useMemo, useState } from "react";

export type Health = {
  service: string;
  postgres_version: string;
  clickhouse_version: string;
};

export type Summary = {
  postgres_events: number;
  clickhouse_events: number;
};

export type EventResponse = {
  id: number;
  message: string;
};

export function useApiUrl() {
  return useMemo(
    () => process.env.NEXT_PUBLIC_API_URL ?? "http://localhost:8080",
    [],
  );
}

export function useStackStatus(apiUrl: string) {
  const [health, setHealth] = useState<Health | null>(null);
  const [summary, setSummary] = useState<Summary | null>(null);
  const [isLoading, setIsLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    setIsLoading(true);
    setError(null);

    try {
      const [healthResponse, summaryResponse] = await Promise.all([
        fetch(`${apiUrl}/health`, { cache: "no-store" }),
        fetch(`${apiUrl}/api/summary`, { cache: "no-store" }),
      ]);

      if (!healthResponse.ok || !summaryResponse.ok) {
        throw new Error("backend returned an unhealthy response");
      }

      setHealth(await healthResponse.json());
      setSummary(await summaryResponse.json());
    } catch (refreshError) {
      setError(toErrorMessage(refreshError, "failed to reach backend"));
    } finally {
      setIsLoading(false);
    }
  }, [apiUrl]);

  useEffect(() => {
    let isActive = true;

    async function loadInitialData() {
      try {
        const [healthResponse, summaryResponse] = await Promise.all([
          fetch(`${apiUrl}/health`, { cache: "no-store" }),
          fetch(`${apiUrl}/api/summary`, { cache: "no-store" }),
        ]);

        if (!healthResponse.ok || !summaryResponse.ok) {
          throw new Error("backend returned an unhealthy response");
        }

        if (isActive) {
          setHealth(await healthResponse.json());
          setSummary(await summaryResponse.json());
        }
      } catch (refreshError) {
        if (isActive) {
          setError(toErrorMessage(refreshError, "failed to reach backend"));
        }
      }
    }

    void loadInitialData();

    return () => {
      isActive = false;
    };
  }, [apiUrl]);

  return {
    error,
    health,
    isLoading,
    refresh,
    setError,
    setIsLoading,
    summary,
  };
}

export function useCreateEvent(apiUrl: string, onCreated: () => Promise<void>) {
  const [lastEvent, setLastEvent] = useState<EventResponse | null>(null);

  const createEvent = useCallback(
    async (message: string) => {
      const response = await fetch(`${apiUrl}/api/events`, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ message }),
      });

      if (!response.ok) {
        throw new Error("event was rejected by the backend");
      }

      const event = await response.json();
      setLastEvent(event);
      await onCreated();
    },
    [apiUrl, onCreated],
  );

  return { createEvent, lastEvent };
}

function toErrorMessage(error: unknown, fallback: string) {
  return error instanceof Error ? error.message : fallback;
}
