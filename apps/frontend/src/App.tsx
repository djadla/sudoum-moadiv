import { useEffect, useState } from "react";
import { getAppInfo } from "./api/app";
import { type ApiError, toApiError } from "./api/client";
import type { AppInfo } from "./api/generated/AppInfo";

type State =
  | { status: "loading" }
  | { status: "ready"; info: AppInfo }
  | { status: "failed"; error: ApiError };

export function App() {
  const [state, setState] = useState<State>({ status: "loading" });

  useEffect(() => {
    let active = true;
    getAppInfo().then(
      (info) => active && setState({ status: "ready", info }),
      (cause: unknown) => active && setState({ status: "failed", error: toApiError(cause) }),
    );
    return () => {
      active = false;
    };
  }, []);

  return (
    <main>
      <h1>moadiv</h1>
      <AppVersion state={state} />
    </main>
  );
}

function AppVersion({ state }: { state: State }) {
  switch (state.status) {
    case "loading":
      return <p role="status">버전을 불러오는 중</p>;
    case "ready":
      return <p>버전 {state.info.version}</p>;
    case "failed":
      return (
        <p role="alert">
          {state.error.message} ({state.error.code})
        </p>
      );
  }
}
