import { beforeEach, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import "@/lib/i18n";
import { TranslateAllDialog } from "@/components/TranslateAllDialog";
import { DEFAULT_SETTINGS, useSettingsStore } from "@/stores/settings";

beforeEach(() => {
  useSettingsStore.setState({ settings: { ...DEFAULT_SETTINGS } });
});

function dialog(open: boolean, onStart = vi.fn()) {
  return (
    <TranslateAllDialog
      open={open}
      segmentCount={10}
      fileCount={2}
      onStart={onStart}
      onCancel={vi.fn()}
    />
  );
}

const work = () => screen.getByLabelText("Durée de travail (min)");
const rest = () => screen.getByLabelText("Durée de pause (min)");
const start = () =>
  userEvent.click(screen.getByRole("button", { name: "Démarrer" }));

it("proposes 20 min of work and 3 min of rest by default", async () => {
  const onStart = vi.fn();
  render(dialog(true, onStart));
  expect(work()).toHaveValue(20);
  expect(rest()).toHaveValue(3);
  await start();
  expect(onStart).toHaveBeenCalledWith(20, 3);
});

it("proposes the saved pauses each time it opens", () => {
  const { rerender } = render(dialog(false));
  useSettingsStore.setState({
    settings: { ...DEFAULT_SETTINGS, restEveryMins: 45, restMins: 0 },
  });
  rerender(dialog(true));
  expect(work()).toHaveValue(45);
  expect(rest()).toHaveValue(0);
});

it("accepts no rest at all, and falls back when a field is empty", async () => {
  const onStart = vi.fn();
  render(dialog(true, onStart));
  await userEvent.clear(work());
  await userEvent.clear(rest());
  await userEvent.type(rest(), "0");
  await start();
  expect(onStart).toHaveBeenCalledWith(20, 0);
});
