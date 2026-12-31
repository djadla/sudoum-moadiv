import { invoke } from "@tauri-apps/api/core";
import type { CommandError } from "./generated/CommandError";

/** Rust가 준 오류이거나, 명령까지 가지 못한 오류(UNKNOWN)다. */
export type ApiError = CommandError | { code: "UNKNOWN"; message: string };

/** 화면은 invoke를 직접 부르지 않고 src/api의 함수를 거친다. */
export function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  return invoke<T>(command, args);
}

export function toApiError(cause: unknown): ApiError {
  if (isCommandError(cause)) {
    return cause;
  }
  return { code: "UNKNOWN", message: "알 수 없는 오류가 발생했습니다." };
}

function isCommandError(cause: unknown): cause is CommandError {
  return (
    typeof cause === "object" &&
    cause !== null &&
    "code" in cause &&
    typeof cause.code === "string" &&
    "message" in cause &&
    typeof cause.message === "string"
  );
}
