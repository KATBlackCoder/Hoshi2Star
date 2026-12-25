import {
  act,
  createEvent,
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import { App } from "./App";
import { fakeServer } from "./fakeServer";
import { openSession } from "./session";

const field = (source: string) =>
  screen.findByLabelText<HTMLTextAreaElement>(`Traduction de : ${source}`);
const open = (server: ReturnType<typeof fakeServer>) =>
  render(<App opening={Promise.resolve(server.session)} />);

afterEach(() => {
  vi.unstubAllGlobals();
  sessionStorage.clear();
});

describe("lines", () => {
  it("saves with Enter, over the text that was shown, then goes to the next", async () => {
    const server = fakeServer([
      ["はい", "Oui"],
      ["いいえ", "Non"],
    ]);
    open(server);
    const yes = await field("はい");
    await waitFor(() => expect(yes).toHaveFocus());

    await userEvent.type(yes, " !{Shift>}{Enter}{/Shift}Bien sûr{Enter}");

    await waitFor(() => expect(server.lines[0].target).toBe("Oui !\nBien sûr"));
    expect(
      server.sent("PUT").find(({ body }) => "expected" in (body as object)),
    ).toMatchObject({ body: { target: "Oui !\nBien sûr", expected: "Oui" } });
    expect(await field("いいえ")).toHaveFocus();
    expect(await screen.findByText(/^Enregistré :/)).toBeVisible();
  });

  it("leaves Enter to the Japanese input method", async () => {
    const server = fakeServer([["はい", "Oui"]]);
    open(server);
    const yes = await field("はい");
    fireEvent.change(yes, { target: { value: "はいよ" } });

    fireEvent.keyDown(yes, { key: "Enter", isComposing: true });
    // Safari: the composition has just ended, the key is still its own.
    fireEvent.keyDown(yes, { key: "Enter", keyCode: 229 });
    const escape = createEvent.keyDown(yes, {
      key: "Escape",
      isComposing: true,
    });
    fireEvent(yes, escape);

    expect(escape.defaultPrevented).toBe(false);
    expect(yes).toHaveValue("はいよ");
    expect(server.lines[0].target).toBe("Oui");
    fireEvent.keyDown(yes, { key: "Enter" });
    await waitFor(() => expect(server.lines[0].target).toBe("はいよ"));
  });

  it("drops what was typed with Escape", async () => {
    const server = fakeServer([["はい", "Oui"]]);
    open(server);
    const yes = await field("はい");
    await userEvent.type(yes, " !{Escape}");
    expect(yes).toHaveValue("Oui");
    expect(server.lines[0].target).toBe("Oui");
  });

  it("shows both texts when the line changed elsewhere, and replaces nothing alone", async () => {
    const server = fakeServer([
      ["はい", "Oui"],
      ["いいえ", "Non"],
    ]);
    open(server);
    const yes = await field("はい");
    fireEvent.change(yes, { target: { value: "Ouais" } });
    server.lines[0].target = "Certainement";
    fireEvent.keyDown(yes, { key: "Enter" });

    const alert = await screen.findByRole("alert");
    expect(alert).toHaveTextContent("Certainement");
    expect(yes).toHaveValue("Ouais");
    expect(server.lines[0].target).toBe("Certainement");
    // Enter does not choose for the user.
    fireEvent.keyDown(yes, { key: "Enter" });
    expect(server.lines[0].target).toBe("Certainement");

    await userEvent.click(
      within(alert).getByRole("button", { name: /Enregistrer ma saisie/ }),
    );
    await waitFor(() => expect(server.lines[0].target).toBe("Ouais"));
    await waitFor(() => expect(screen.queryByRole("alert")).toBeNull());
  });

  it("leaves the last line of a list only once it is saved", async () => {
    const texts = Array.from({ length: 51 }, (_, index): [string, string] => [
      `行${index + 1}`,
      `Ligne ${index + 1}`,
    ]);
    const server = fakeServer(texts);
    server.pending = true;
    open(server);
    const last = await field("行50");
    fireEvent.change(last, { target: { value: "Moi" } });
    fireEvent.keyDown(last, { key: "Enter" });
    expect(await screen.findByRole("alert")).toHaveTextContent(
      "segment_pending_in_run",
    );
    expect(last).toHaveValue("Moi");

    server.pending = false;
    fireEvent.keyDown(last, { key: "Enter" });
    await waitFor(async () => expect(await field("行51")).toHaveFocus());
    expect(server.lines[49].target).toBe("Moi");
  });

  it("undoes the last correction", async () => {
    const server = fakeServer([["はい", "Oui"]]);
    open(server);
    const yes = await field("はい");
    await userEvent.type(yes, " !{Enter}");
    await userEvent.click(
      await screen.findByRole("button", { name: "Annuler" }),
    );
    await waitFor(() => expect(yes).toHaveValue("Oui"));
    expect(await screen.findByText(/^Correction annulée/)).toBeVisible();
    expect(screen.queryByRole("button", { name: "Annuler" })).toBeNull();
  });

  it("shows the HTML of a game as text", async () => {
    const html = '<img src="x" onerror="alert(1)"><b>はい</b>';
    const { container } = open(fakeServer([[html, html]]));
    expect(await field(html)).toHaveValue(html);
    expect(container.querySelector("li p")).toHaveTextContent(html);
    expect(container.querySelector("li img, li b")).toBeNull();
  });

  it("lists the lines to correct with their reason, and says when none is left", async () => {
    const server = fakeServer([
      ["はい", "Oui"],
      ["\\V[1]円", "De l'argent"],
    ]);
    server.session.target.screen = "toCorrect";
    server.status.waiting = { projectId: "p1", title: "Jeu 1" };
    open(server);
    const money = await field("\\V[1]円");
    expect(screen.queryByLabelText("Traduction de : はい")).toBeNull();
    expect(await screen.findByText(/Il manque le code du jeu/)).toBeVisible();
    expect(
      await screen.findByRole("button", { name: "À corriger (1)" }),
    ).toBeVisible();

    fireEvent.change(money, { target: { value: "\\V[1] yens" } });
    fireEvent.keyDown(money, { key: "Enter" });
    await screen.findByText(/^Enregistré :/);
    // The verdict of a line is not the one of the game (WB-D10).
    expect(screen.queryByText(/Plus rien à corriger/)).toBeNull();
    expect(
      await screen.findByText(
        /Plus rien à corriger.*Reviens au terminal/,
        undefined,
        { timeout: 6000 },
      ),
    ).toBeVisible();
  }, 10_000);

  it("searches all the lines", async () => {
    open(
      fakeServer([
        ["はい", "Oui"],
        ["いいえ", "Non"],
      ]),
    );
    await field("はい");
    await userEvent.type(screen.getByRole("searchbox"), "Non");
    await waitFor(() =>
      expect(screen.queryByLabelText("Traduction de : はい")).toBeNull(),
    );
    expect(await field("いいえ")).toBeVisible();
  });

  it("keeps what was typed when the program is stopped, or another game shown", async () => {
    const server = fakeServer([["はい", "Oui"]]);
    server.status.waiting = { projectId: "p2", title: "Jeu 2" };
    open(server);
    fireEvent.change(await field("はい"), { target: { value: "Ouais" } });
    expect(screen.getByText(/Le terminal attend sur « Jeu 2 »/)).toBeVisible();

    const games = screen.getByLabelText("Jeu");
    await screen.findByRole("option", { name: "Jeu 2" });
    await userEvent.selectOptions(games, "p2");
    await userEvent.selectOptions(games, "p1");
    expect(await field("はい")).toHaveValue("Ouais");

    server.stopped = true;
    expect(
      await screen.findByText(/Le programme est arrêté/, undefined, {
        timeout: 4000,
      }),
    ).toHaveTextContent("Tes saisies restent affichées");
    expect(await field("はい")).toHaveValue("Ouais");
  }, 10_000);
});

it("shows the progress, and what to do in the terminal", async () => {
  const server = fakeServer([
    ["はい", "Oui"],
    ["いいえ", ""],
  ]);
  server.session.target.screen = "progress";
  server.status.busy = true;
  server.status.run = { done: 1, total: 2 };
  open(server);
  expect(await screen.findByRole("progressbar")).toHaveAttribute(
    "aria-valuenow",
    "50",
  );
  expect(
    screen.getByText("Traduction en cours : 1 sur 2 lignes"),
  ).toBeVisible();
  server.status.busy = false;
  server.status.run = null;
  expect(
    await screen.findByText(/« Tout faire » traduit/, undefined, {
      timeout: 4000,
    }),
  ).toBeVisible();
});

describe("opening", () => {
  it("changes the ticket for a session, and erases it from the address", async () => {
    const server = fakeServer([]);
    window.history.replaceState(null, "", "/#ticket");
    const fetched = vi.fn(async (...sent: unknown[]) => {
      void sent;
      expect(window.location.hash).toBe("");
      return Response.json(server.session);
    });
    vi.stubGlobal("fetch", fetched);
    expect(await openSession()).toEqual(server.session);
    expect(fetched.mock.calls[0]).toMatchObject([
      "/api/session",
      { body: '{"ticket":"ticket"}' },
    ]);
    // Reloaded: the tab still has its session.
    expect(await openSession()).toEqual(server.session);
    expect(fetched).toHaveBeenCalledTimes(1);
  });

  it("says to open it from the terminal without a session", async () => {
    vi.stubGlobal("navigator", { ...navigator, language: "fr-FR" });
    render(<App opening={Promise.resolve(null)} />);
    expect(await screen.findByText(/depuis le terminal/)).toBeVisible();
    await act(async () => {});
  });
});
