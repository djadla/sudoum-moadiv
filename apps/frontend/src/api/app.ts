import { call } from "./client";
import type { AppInfo } from "./generated/AppInfo";

export function getAppInfo(): Promise<AppInfo> {
  return call<AppInfo>("get_app_info");
}
