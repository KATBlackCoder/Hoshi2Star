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

const row = async (source: string) =>
  (await field(source)).closest<HTMLElement>("tr")!;
const many = (length: number) =>
  Array.from({ length }, (_, index): [string, string] => [
    `行${index + 1}`,
    `Ligne ${index + 1}`,
  ]);

afterEach(() => {
  vi.restoreAllMocks();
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
    const server = fakeServer(many(51));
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

  it("keeps the number of a line, and what was typed, from page to page", async () => {
    const server = fakeServer(many(60), (index) => (index < 55 ? 1 : 2));
    server.status.linesPerPage = 25;
    open(server);
    fireEvent.change(await field("行3"), { target: { value: "Moi" } });
    const page = screen.getByLabelText("Page");

    // Too far leads to the last one.
    await userEvent.type(page, "99{Enter}");
    await waitFor(async () => expect(await field("行51")).toHaveFocus());
    expect(page).toHaveValue("3");
    expect(screen.getByText("sur 3")).toBeVisible();
    expect(screen.getByRole("button", { name: "Suivantes" })).toBeDisabled();
    expect(screen.queryByLabelText("Traduction de : 行3")).toBeNull();

    await userEvent.selectOptions(
      screen.getByLabelText("Fichier affiché"),
      "Map2.json (5)",
    );
    await waitFor(() =>
      expect(screen.queryByLabelText("Traduction de : 行51")).toBeNull(),
    );
    expect(within(await row("行57")).getByText("57")).toBeVisible();
    expect(screen.getByText(/qu'une partie : 5 sur 60/)).toBeVisible();

    await userEvent.click(screen.getByRole("button", { name: "Tout montrer" }));
    expect(await field("行3")).toHaveValue("Moi");
    expect(server.lines[2].target).toBe("Ligne 3");

    await userEvent.type(page, "2{Enter}");
    await field("行26");
    await userEvent.type(page, "0{Enter}");
    expect(await field("行3")).toHaveValue("Moi");
  });

  it("keeps the same line in sight with more or fewer lines, and the choice for the next time", async () => {
    const server = fakeServer(many(230));
    open(server);
    await field("行1");
    const lines = screen.getByLabelText("Par page");
    const page = screen.getByLabelText("Page");
    await userEvent.type(page, "3{Enter}");
    await field("行130");
    // jsdom places nothing: the lines from 130 are in sight.
    vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockImplementation(
      function (this: HTMLElement) {
        const line = Number(this.dataset.line?.slice(1) ?? 130);
        const isBox = this.dataset.line === undefined;
        return this.tagName === "THEAD"
          ? new DOMRect(0, 0, 9, 9)
          : new DOMRect(
              0,
              isBox ? 0 : (line - 130) * 20 + 10,
              9,
              isBox ? 90 : 19,
            );
      },
    );
    const scrolled = vi.spyOn(HTMLElement.prototype, "scrollIntoView");
    await userEvent.selectOptions(lines, "25");
    await waitFor(() => expect(page).toHaveValue("6"));
    await field("行126");
    await waitFor(async () =>
      expect(scrolled.mock.contexts).toContain(await row("行130")),
    );
    expect(lines).toHaveFocus();
    expect(
      server
        .sent("PUT")
        .filter(({ path }) => path === "/api/lines-per-page")
        .map(({ body }) => body),
    ).toEqual([{ linesPerPage: 25 }]);

    await userEvent.selectOptions(lines, "200");
    await waitFor(() => expect(page).toHaveValue("1"));
    expect(await field("行200")).toBeVisible();
    expect(screen.queryByLabelText("Traduction de : 行201")).toBeNull();
  }, 15_000);

  it("searches one file for the lines to correct, and counts the whole game", async () => {
    const server = fakeServer(
      [
        ["猫", ""],
        ["犬", ""],
        ["猫", ""],
        ["鳥", ""],
        ["魚", "Poisson"],
      ],
      (index) => (index < 2 ? 1 : 2),
    );
    server.session.target.screen = "toCorrect";
    open(server);
    await field("鳥");
    await userEvent.selectOptions(
      screen.getByLabelText("Fichier affiché"),
      "Map2.json (3)",
    );
    await userEvent.type(screen.getByRole("searchbox"), "猫");
    expect(await screen.findByText(/qu'une partie : 1 sur 4/)).toBeVisible();
    await waitFor(() =>
      expect(screen.getAllByRole("textbox", { name: /猫/ })).toHaveLength(1),
    );
    expect(within(await row("猫")).getByText("3")).toBeVisible();
    expect(
      screen.getByRole("button", { name: "À corriger (4)" }),
    ).toHaveAttribute("aria-pressed", "true");

    await userEvent.click(
      screen.getByRole("button", { name: "Signalées (0)" }),
    );
    expect(await screen.findByText(/^Aucune ligne de ce genre/)).toBeVisible();
  });

  it("shows the page before once nothing is left on the last one", async () => {
    const server = fakeServer(many(30).map(([source]) => [source, ""]));
    server.status.linesPerPage = 25;
    server.session.target.screen = "toCorrect";
    open(server);
    await field("行1");
    await userEvent.type(screen.getByLabelText("Page"), "2{Enter}");
    await field("行30");
    for (const line of server.lines.slice(20)) line.target = "Fait";
    // Read again by the control, from another screen of the same game.
    await userEvent.click(screen.getByRole("button", { name: /^À corriger/ }));
    await waitFor(() => expect(screen.getByLabelText("Page")).toHaveValue("1"));
    expect(await field("行20")).toBeVisible();
  });

  it("goes on to the first line not shown yet when lines have left the list", async () => {
    const server = fakeServer(many(80).map(([source]) => [source, ""]));
    server.status.linesPerPage = 25;
    open(server);
    await field("行1");
    await userEvent.click(
      screen.getByRole("button", { name: /^Non traduites/ }),
    );
    // All of the page but two lines, and one typed without being saved.
    for (const line of server.lines.slice(2, 25)) line.target = "Fait";
    fireEvent.change(await field("行2"), { target: { value: "Moi" } });
    await userEvent.click(screen.getByRole("button", { name: "Suivantes" }));
    await waitFor(async () => expect(await field("行26")).toHaveFocus());
    expect(await field("行50")).toBeVisible();
    // The two lines left come before: counted, and one step back.
    expect(screen.getByText("Lignes 3 à 27 sur 57")).toBeVisible();
    expect(screen.getByLabelText("Page")).toHaveValue("2");
    expect(screen.getByText("sur 4")).toBeVisible();

    await userEvent.click(screen.getByRole("button", { name: "Précédentes" }));
    expect(await field("行2")).toHaveValue("Moi");
    expect(screen.getByText("Lignes 1 à 25 sur 57")).toBeVisible();
    await userEvent.type(screen.getByLabelText("Page"), "3{Enter}");
    await waitFor(async () => expect(await field("行74")).toHaveFocus());
    expect(screen.getByText("Lignes 51 à 57 sur 57")).toBeVisible();
    expect(screen.getByRole("button", { name: "Suivantes" })).toBeDisabled();
  });

  it("does the same with Enter when a corrected line no longer holds the text searched, then with Undo", async () => {
    const server = fakeServer(many(60).map(([source]) => [source, "Vieux"]));
    server.status.linesPerPage = 25;
    open(server);
    // At once: a pause between two letters would read the list twice.
    fireEvent.change(await screen.findByRole("searchbox"), {
      target: { value: "Vieux" },
    });
    await screen.findByText(/qu'une partie/);
    const last = await field("行25");
    for (const line of server.lines.slice(0, 24)) line.target = "Neuf";
    fireEvent.change(last, { target: { value: "Neuf" } });
    fireEvent.keyDown(last, { key: "Enter" });
    await waitFor(async () => expect(await field("行26")).toHaveFocus());
    expect(screen.getByText("Lignes 1 à 25 sur 35")).toBeVisible();
    const previous = screen.getByRole("button", { name: "Précédentes" });
    expect(previous).toBeDisabled();

    // The line is back in the list, before this page.
    await userEvent.click(screen.getByRole("button", { name: "Annuler" }));
    expect(await screen.findByText("Lignes 2 à 26 sur 36")).toBeVisible();
    expect(await field("行26")).toBeVisible();
    await userEvent.click(screen.getByRole("button", { name: "Suivantes" }));
    await waitFor(async () => expect(await field("行51")).toHaveFocus());
    await userEvent.click(previous);
    await userEvent.click(await waitFor(() => previous));
    expect(await field("行25")).toBeVisible();
  });

  it("stays on the same lines when a check comes after the page was turned", async () => {
    const server = fakeServer(many(80).map(([source]) => [source, ""]));
    server.status.linesPerPage = 25;
    server.session.target.screen = "toCorrect";
    open(server);
    const last = await field("行25");
    for (const line of server.lines.slice(0, 24)) line.target = "Fait";
    fireEvent.change(last, { target: { value: "Fait" } });
    fireEvent.keyDown(last, { key: "Enter" });
    await waitFor(async () => expect(await field("行26")).toHaveFocus());

    await screen.findByRole(
      "button",
      { name: "À corriger (55)" },
      {
        timeout: 6000,
      },
    );
    expect(await screen.findByText("Lignes 1 à 25 sur 55")).toBeVisible();
    expect(await field("行26")).toHaveFocus();
    await userEvent.click(screen.getByRole("button", { name: "Suivantes" }));
    await waitFor(async () => expect(await field("行51")).toHaveFocus());
  }, 10_000);

  it("goes to the first page of a search that finds nothing", async () => {
    const server = fakeServer(many(3));
    open(server);
    await userEvent.type(await screen.findByRole("searchbox"), "absent");
    expect(await screen.findByText(/^Aucune ligne de ce genre/)).toBeVisible();
    await userEvent.type(screen.getByLabelText("Page"), "{Enter}");
    await waitFor(() => {
      const read = server.sent("GET").filter(({ path }) => /absent/.test(path));
      expect(read.length).toBeGreaterThan(1);
    });
    expect(await screen.findByText(/^Aucune ligne de ce genre/)).toBeVisible();
    expect(screen.queryByRole("alert")).toBeNull();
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
    expect(container.querySelector("td p")).toHaveTextContent(html);
    expect(container.querySelector("td img, td b")).toBeNull();
  });

  it("lists the lines to correct with their reason, and says when none is left", async () => {
    const server = fakeServer([
      ["はい", "Oui"],
      ["\\V[1]円", "De l'argent"],
    ]);
    server.session.target.screen = "toCorrect";
    server.status.waiting = {
      projectId: "p1",
      title: "Jeu 1",
      screen: "toCorrect",
    };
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
    server.status.waiting = {
      projectId: "p2",
      title: "Jeu 2",
      screen: "toCorrect",
    };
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

describe("what is shown at a glance", () => {
  const checks = (server: ReturnType<typeof fakeServer>) =>
    server.sent("GET").filter(({ path }) => path.includes("/check"));

  it("tells the state of a line by a word too, and never that it is right without a check", async () => {
    const server = fakeServer([
      ["\\V[1]枚", "Des pièces"],
      ["はい", "Oui"],
      ["いいえ", ""],
    ]);
    // Not checked while the game is being translated.
    server.status.busy = true;
    open(server);
    expect(await row("はい")).toHaveTextContent("Traduite");
    expect(await row("\\V[1]枚")).toHaveTextContent("Traduite");
    expect(await row("いいえ")).toHaveTextContent("Non traduite");
    expect(checks(server)).toHaveLength(0);

    server.status.busy = false;
    await waitFor(
      async () => expect(await row("\\V[1]枚")).toHaveTextContent("À corriger"),
      { timeout: 4000 },
    );
    expect(await row("はい")).toHaveTextContent("Bonne");
    expect(await row("いいえ")).toHaveTextContent("Non traduite");

    await userEvent.click(screen.getByRole("button", { name: /^À corriger/ }));
    await waitFor(async () =>
      expect(await row("\\V[1]枚")).toHaveTextContent("À corriger"),
    );
    expect(await field("\\V[1]枚")).toBeInvalid();
    expect(await row("いいえ")).toHaveTextContent("Non traduite");
    expect(await field("いいえ")).not.toBeInvalid();
    fireEvent.change(await field("\\V[1]枚"), {
      target: { value: "\\V[1] pièces" },
    });
    fireEvent.keyDown(await field("\\V[1]枚"), { key: "Enter" });
    await waitFor(async () =>
      expect(await row("\\V[1]枚")).toHaveTextContent("Bonne"),
    );
  });

  it("asks once for a check that fails, and leaves the lines readable", async () => {
    const server = fakeServer([["はい", "Oui"]]);
    server.isCheckBroken = true;
    open(server);
    expect(await row("はい")).toHaveTextContent("Traduite");
    await waitFor(() => expect(checks(server)).toHaveLength(1));
    // Longer than the page waits before it looks at the status again.
    await act(() => new Promise((resolve) => setTimeout(resolve, 2500)));
    await userEvent.click(screen.getByRole("button", { name: "Avancement" }));
    await userEvent.click(screen.getByRole("button", { name: "Lignes" }));
    expect(await row("はい")).toHaveTextContent("Traduite");
    expect(checks(server)).toHaveLength(1);
  });

  it("counts what is left to correct beside the screens, with one check for all of them", async () => {
    const server = fakeServer([
      ["\\V[1]枚", "Des pièces"],
      ["はい", "Oui"],
    ]);
    server.session.target.screen = "progress";
    open(server);
    await screen.findByRole("progressbar");
    expect(screen.queryByText("À corriger")).toBeNull();
    // Nothing is known: the export is what comes next.
    expect(screen.getByText(/Tu peux exporter le jeu ici/)).toBeVisible();
    expect(checks(server)).toHaveLength(0);
    // The lines ask for it, whatever the list: also once loaded again.
    await userEvent.click(screen.getByRole("button", { name: "Lignes" }));
    await waitFor(async () =>
      expect(await row("\\V[1]枚")).toHaveTextContent("À corriger"),
    );
    const count = { name: "Lignes · 1 à corriger" };
    expect(await screen.findByRole("button", count)).toBeVisible();
    const before = checks(server).length;
    await userEvent.click(screen.getByRole("button", { name: "Avancement" }));
    expect(screen.getByText("À corriger").parentElement).toHaveTextContent("1");
    expect(checks(server)).toHaveLength(before);
    await userEvent.click(
      screen.getByRole("button", { name: "Voir les lignes à corriger" }),
    );
    expect(await field("\\V[1]枚")).toBeVisible();
  });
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

describe("export", () => {
  const button = () => screen.findByRole("button", { name: "Exporter le jeu" });
  const exports = (server: ReturnType<typeof fakeServer>) =>
    server.sent("POST").filter(({ path }) => path.endsWith("/export"));
  const openProgress = (server: ReturnType<typeof fakeServer>) => {
    server.session.target.screen = "progress";
    return open(server);
  };

  it("says where the zip is, with its warnings, then opens its folder", async () => {
    const server = fakeServer([["はい", "Oui"]]);
    server.exported.warnings = ["Ce jeu ne connaît pas les accents."];
    openProgress(server);
    await userEvent.click(await button());

    expect(await screen.findByText("Le zip est prêt.")).toBeVisible();
    expect(screen.getByText("Ton jeu est prêt")).toBeVisible();
    expect(screen.getByText("/jeux/un/hoshi2star.zip")).toBeVisible();
    expect(screen.getByText("1 sur 1")).toBeVisible();
    expect(screen.getByText(/ne connaît pas les accents/)).toBeVisible();
    expect(screen.getByText(/^Pour jouer/)).toBeVisible();
    // Only the project is sent.
    expect(exports(server)).toEqual([
      { method: "POST", path: "/api/projects/p1/export", body: {} },
    ]);

    await userEvent.click(
      screen.getByRole("button", { name: "Ouvrir le dossier du zip" }),
    );
    expect(await screen.findByText(/Le voici : \/jeux\/un$/)).toBeVisible();
    expect(server.sent("POST").pop()).toEqual({
      method: "POST",
      path: "/api/projects/p1/export/folder",
      body: {},
    });
  });

  it("leads from a refusal to the lines to correct", async () => {
    const server = fakeServer([
      ["はい", "Oui"],
      ["いいえ", ""],
    ]);
    openProgress(server);
    await userEvent.click(await button());
    expect(await screen.findByRole("alert")).toHaveTextContent(
      "ne sont pas traduites",
    );
    expect(screen.queryByText("Le zip est prêt.")).toBeNull();
    await userEvent.click(
      screen.getByRole("button", { name: "Voir les lignes à corriger" }),
    );
    expect(await field("いいえ")).toBeVisible();
    expect(screen.queryByLabelText("Traduction de : はい")).toBeNull();
  });

  it("asks first when texts of this game are not saved", async () => {
    const server = fakeServer([["はい", "Oui"]]);
    open(server);
    await userEvent.type(await field("はい"), " !");
    await userEvent.click(screen.getByRole("button", { name: "Avancement" }));
    await userEvent.click(await button());
    expect(await screen.findByRole("alert")).toHaveTextContent(/^1 saisie/);
    await userEvent.click(screen.getByRole("button", { name: "Revenir" }));
    expect(exports(server)).toHaveLength(0);

    await userEvent.click(await button());
    await userEvent.click(
      await screen.findByRole("button", { name: "Exporter sans" }),
    );
    expect(await screen.findByText("Le zip est prêt.")).toBeVisible();
    await userEvent.click(screen.getByRole("button", { name: "Lignes" }));
    expect(await field("はい")).toHaveValue("Oui !");
  });

  it("runs once, is not called a translation, and keeps what is typed meanwhile", async () => {
    const server = fakeServer([["はい", "Oui"]]);
    server.isExportLong = true;
    server.session.target.screen = "toCorrect";
    open(server);
    // Offered where nothing is left to correct.
    fireEvent.click(await button());
    expect(await screen.findByText(/^Export en cours…/)).toBeVisible();
    server.status.busy = true;
    expect(await screen.findByText("Export en cours")).toBeVisible();
    expect(screen.queryByText(/Travail|Traduction en cours/)).toBeNull();

    await userEvent.click(screen.getByRole("button", { name: "Toutes (1)" }));
    const yes = await field("はい");
    await userEvent.type(yes, " !{Enter}");
    expect(await screen.findByRole("alert")).toHaveTextContent(
      "export_running",
    );
    expect(yes).toHaveValue("Oui !");
    expect(server.lines[0].target).toBe("Oui");

    server.status.busy = false;
    act(() => server.endExport!());
    expect(await screen.findByText("Le zip est prêt.")).toBeVisible();
    expect(exports(server)).toHaveLength(1);
    // The zip does not hold this correction: nothing says it is ready.
    fireEvent.keyDown(yes, { key: "Enter" });
    await waitFor(() => expect(server.lines[0].target).toBe("Oui !"));
    await waitFor(() =>
      expect(screen.queryByText("Le zip est prêt.")).toBeNull(),
    );
  });

  it("checks nothing while it runs, even before the status says so, then once", async () => {
    const server = fakeServer([["はい", "Oui"]]);
    const checks = () =>
      server.sent("GET").filter(({ path }) => path.includes("limit=0"));
    server.isExportLong = true;
    openProgress(server);
    await userEvent.click(await button());
    expect(await screen.findByText(/^Export en cours…/)).toBeVisible();
    await userEvent.click(screen.getByRole("button", { name: "Lignes" }));
    expect(await row("はい")).toHaveTextContent("Traduite");
    expect(checks()).toHaveLength(0);

    act(() => server.endExport!());
    await waitFor(async () =>
      expect(await row("はい")).toHaveTextContent("Bonne"),
    );
    expect(checks()).toHaveLength(1);
  });

  it("shows the end of an export started before the page was loaded again", async () => {
    const server = fakeServer([["はい", "Oui"]]);
    server.status.export = { running: true, answer: null };
    server.status.busy = true;
    openProgress(server);
    expect(await screen.findByText(/^Export en cours…/)).toBeVisible();
    expect(await button()).toBeDisabled();
    server.exported.unchanged = true;
    server.status.busy = false;
    server.status.export = { running: false, answer: server.exported };
    expect(
      await screen.findByText(/^Rien de nouveau/, {}, { timeout: 4000 }),
    ).toBeVisible();
    expect(exports(server)).toHaveLength(0);
  });
});
