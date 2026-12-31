import { clearMocks, mockIPC } from "@tauri-apps/api/mocks";
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";
import { App } from "./App";

afterEach(() => {
  cleanup();
  clearMocks();
});

test("응답이_오기_전에는_불러오는_중을_보여준다", () => {
  mockIPC(() => new Promise(() => {}));

  render(<App />);

  expect(screen.getByRole("status").textContent).toBe("버전을 불러오는 중");
});

test("앱_버전_명령의_결과를_보여준다", async () => {
  const commands: string[] = [];
  mockIPC((command) => {
    commands.push(command);
    return { version: "1.2.3" };
  });

  render(<App />);

  expect((await screen.findByText(/^버전 1/)).textContent).toBe("버전 1.2.3");
  expect(commands).toEqual(["get_app_info"]);
});

test("명령이_실패하면_메시지와_코드를_보여준다", async () => {
  mockIPC(() => Promise.reject({ code: "DATABASE_OPEN", message: "열지 못했습니다." }));

  render(<App />);

  expect((await screen.findByRole("alert")).textContent).toBe("열지 못했습니다. (DATABASE_OPEN)");
});

test("모양을_모르는_오류는_내용을_드러내지_않는다", async () => {
  mockIPC(() => Promise.reject("내부 오류 내용"));

  render(<App />);

  expect((await screen.findByRole("alert")).textContent).toBe(
    "알 수 없는 오류가 발생했습니다. (UNKNOWN)",
  );
});
