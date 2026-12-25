import {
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
import type { Name } from "./types";

const field = (source: string) =>
  screen.findByLabelText<HTMLInputElement>(`Traduction de : ${source}`);
const button = (name: string | RegExp) => screen.findByRole("button", { name });

function name(source: string, target: string | null, lines = 2): Name {
  const examples = [`${source}が来た。`];
  return { id: `n-${source}`, source, target, lines, examples };
}

function open(names: Name[]) {
  const server = fakeServer([
    ["リンだ。", "C'est Lynn."],
    ["はい", "Oui"],
  ]);
  server.names = names;
  server.session.target.screen = "names";
  render(<App opening={Promise.resolve(server.session)} />);
  return server;
}

afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
  sessionStorage.clear();
});

describe("names", () => {
  it("corrects a name with Enter, goes to the next, and leads to the lines without it", async () => {
    const server = open([name("リン", "Lynn"), name("アオイ", "Aoi")]);
    const rin = await field("リン");
    await waitFor(() => expect(rin).toHaveFocus());
    await userEvent.clear(rin);
    await userEvent.type(rin, "Rin{Enter}");

    await waitFor(() => expect(server.names[0].target).toBe("Rin"));
    expect(server.sent("PUT").slice(-1)[0].body).toEqual({
      target: "Rin",
      expected: "Lynn",
    });
    expect(await field("アオイ")).toHaveFocus();
    expect(
      await screen.findByText(/2 lignes déjà traduites n'ont pas ce nom/),
    ).toBeVisible();
    expect(
      screen.getByText(/« Relire les noms » propose de retraduire 2 lignes/),
    ).toBeVisible();

    await userEvent.click(await button("Voir ces lignes"));
    expect(await field("リンだ。")).toBeVisible();
    expect(screen.getByText(/traduites sans « Rin »/)).toBeVisible();
    expect(screen.queryByLabelText("Traduction de : はい")).toBeNull();
    await userEvent.click(await button("Tout montrer"));
    expect(await field("はい")).toBeVisible();
  });

  it("says once what was saved, and not again on coming back", async () => {
    open([name("リン", "Lynn")]);
    const rin = await field("リン");
    fireEvent.change(rin, { target: { value: "Rin" } });
    fireEvent.keyDown(rin, { key: "Enter" });
    expect(await screen.findByText(/^Enregistré : リン → Rin/)).toBeVisible();
    await userEvent.click(await button(/^Lignes/));
    await field("はい");
    await userEvent.click(await button("Noms"));
    expect(await field("リン")).toHaveValue("Rin");
    expect(screen.queryByText(/^Enregistré/)).toBeNull();
  });

  it("leaves Enter to the Japanese input method, in the list and in the form", async () => {
    const server = open([name("リン", "Lynn")]);
    const rin = await field("リン");
    fireEvent.change(rin, { target: { value: "リ" } });
    fireEvent.keyDown(rin, { key: "Enter", isComposing: true });
    fireEvent.keyDown(rin, { key: "Enter", keyCode: 229 });
    expect(
      server.sent("PUT").filter(({ body }) => "expected" in (body as object)),
    ).toEqual([]);
    expect(rin).toHaveValue("リ");

    await userEvent.click(await button("Ajouter un nom…"));
    const source = screen.getByLabelText("Nom, écrit comme dans le jeu");
    const enter = createEvent.keyDown(source, { key: "Enter", keyCode: 229 });
    fireEvent(source, enter);
    expect(enter.defaultPrevented).toBe(true);
  });

  it("writes nothing over a name changed elsewhere, and lets choose", async () => {
    const server = open([name("リン", "Lynn")]);
    const rin = await field("リン");
    fireEvent.change(rin, { target: { value: "Rin" } });
    server.names = [name("リン", "Rinne")];
    fireEvent.keyDown(rin, { key: "Enter" });

    const alert = await screen.findByRole("alert");
    expect(alert).toHaveTextContent("Rinne");
    expect(rin).toHaveValue("Rin");
    fireEvent.keyDown(rin, { key: "Enter" });
    expect(server.names[0].target).toBe("Rinne");
    await userEvent.click(
      within(alert).getByRole("button", { name: /Enregistrer ma saisie/ }),
    );
    await waitFor(() => expect(server.names[0].target).toBe("Rin"));
    await waitFor(() => expect(screen.queryByRole("alert")).toBeNull());
  });

  it("removes a name from all the games only once confirmed", async () => {
    const server = open([name("リン", "Lynn"), name("アオイ", "Aoi")]);
    await userEvent.click(await button("Retirer リン"));
    expect(screen.getByRole("alert")).toHaveTextContent(/aucun de tes jeux/);
    expect(server.sent("DELETE")).toEqual([]);
    await userEvent.click(await button("Garder ce nom"));
    expect(screen.queryByRole("alert")).toBeNull();

    await userEvent.click(await button("Retirer リン"));
    await userEvent.click(await button("Retirer de tous mes jeux"));
    await waitFor(() =>
      expect(screen.queryByLabelText("Traduction de : リン")).toBeNull(),
    );
    expect(server.sent("DELETE")[0].body).toEqual({ expected: "Lynn" });
    expect(screen.getByText(/リン est retiré de tous tes jeux/)).toBeVisible();
  });

  it("saves no empty translation", async () => {
    const server = open([name("リン", "Lynn")]);
    const rin = await field("リン");
    await userEvent.clear(rin);
    await userEvent.type(rin, "{Enter}");
    expect(screen.getByRole("alert")).toHaveTextContent(/retire-le/);
    await userEvent.type(rin, "{Escape}");
    expect(rin).toHaveValue("Lynn");
    expect(server.names[0].target).toBe("Lynn");
  });

  it("shows the names that contradict each other on top, once each", async () => {
    const rin = name("リン", "Lynn");
    const village = name("リン村", "Rinville");
    const door = name("リン門", "Porte de Rin");
    const server = fakeServer([["はい", "Oui"]]);
    server.names = [rin, village, door];
    server.contradictions = [village, door].map((name) => ({
      name,
      inside: rin,
    }));
    server.session.target.screen = "names";
    render(<App opening={Promise.resolve(server.session)} />);

    expect(await screen.findByText("Des noms se contredisent")).toBeVisible();
    const fields = await screen.findAllByLabelText(/^Traduction de/);
    expect(fields.map((field) => field.getAttribute("aria-label"))).toEqual(
      ["リン", "リン村", "リン門", "リン", "リン村", "リン門"].map(
        (source) => `Traduction de : ${source}`,
      ),
    );
    const states = (word: string) => screen.queryAllByText(word).length;
    expect([states("Signalé"), states("Bon")]).toEqual([6, 0]);
    // One text for the two places of a name.
    fireEvent.change(fields[0], { target: { value: "Rin" } });
    expect(fields[3]).toHaveValue("Rin");
    expect(screen.getByText("1 saisie pas encore enregistrée")).toBeVisible();
    fireEvent.keyDown(fields[0], { key: "Enter" });
    await waitFor(() =>
      expect(screen.queryByText("Des noms se contredisent")).toBeNull(),
    );
    const rinField = await field("リン");
    expect(rinField).toHaveValue("Rin");
    expect([states("Signalé"), states("Bon")]).toEqual([0, 3]);
    // The next one of the top has gone with it.
    await waitFor(() => expect(rinField).toHaveFocus());
  });

  it("says of no name that it is good while others contradict it out of sight", async () => {
    const [rin, village] = [name("リン", "Lynn"), name("リン村", "Rinville")];
    const server = fakeServer([["はい", "Oui"]]);
    server.names = [rin, village, name("門", "")];
    server.contradictions = [{ name: village, inside: rin }];
    server.session.target.screen = "names";
    render(<App opening={Promise.resolve(server.session)} />);
    await screen.findByText("Des noms se contredisent");
    // A search does not bring the pairs.
    await userEvent.type(screen.getByRole("searchbox"), "村");
    expect(await screen.findByText("Traduit")).toBeVisible();
    expect(screen.queryByText("Bon")).toBeNull();
    await userEvent.clear(screen.getByRole("searchbox"));
    expect(await screen.findByText("Non traduit")).toBeVisible();
  });

  it("keeps what was typed from screen to screen, also when a name cannot be saved", async () => {
    const server = open([name("リン", "Lynn")]);
    fireEvent.change(await field("リン"), { target: { value: "Rin" } });
    await userEvent.click(await button("Ajouter un nom…"));
    await userEvent.type(
      screen.getByLabelText("Nom, écrit comme dans le jeu"),
      "猫村",
    );
    expect(screen.getByText("2 saisies pas encore enregistrées")).toBeVisible();
    const leaving = new Event("beforeunload", { cancelable: true });
    window.dispatchEvent(leaving);
    expect(leaving.defaultPrevented).toBe(true);

    await userEvent.click(await button("Lignes"));
    await field("はい");
    await userEvent.click(await button("Noms"));
    const rin = await field("リン");
    expect(rin).toHaveValue("Rin");
    expect(screen.getByLabelText("Nom, écrit comme dans le jeu")).toHaveValue(
      "猫村",
    );
    server.status.busy = true;
    fireEvent.keyDown(rin, { key: "Enter" });
    expect(await screen.findByText("project_busy")).toBeVisible();
    expect(rin).toHaveValue("Rin");
  });

  it("adds a name, and shows the one already there", async () => {
    const server = open([name("リン", "Lynn"), name("アオイ", "Aoi")]);
    await userEvent.click(await button("Ajouter un nom…"));
    const type = async (source: string, target: string) => {
      const form = screen.getByRole("form", { name: "Ajouter un nom…" });
      const [name, translation] = within(form).getAllByRole("textbox");
      await userEvent.clear(name);
      await userEvent.type(name, source);
      await userEvent.clear(translation);
      await userEvent.type(translation, `${target}{Enter}`);
    };
    await type("リン", "Rin");
    await userEvent.click(await button("Le montrer"));
    await waitFor(() =>
      expect(screen.queryByLabelText("Traduction de : アオイ")).toBeNull(),
    );
    expect(server.names[0].target).toBe("Lynn");

    await type("猫村", "Village-Chat");
    expect(await field("猫村")).toHaveValue("Village-Chat");
    expect(screen.queryByRole("form")).toBeNull();
    expect(screen.getByText(/^Enregistré : 猫村 → Village-Chat/)).toBeVisible();
  });

  it("says what to do in the terminal without any name", async () => {
    const server = fakeServer([["はい", "Oui"]]);
    server.scanned = false;
    server.session.target.screen = "names";
    server.status.waiting = {
      projectId: "p1",
      title: "Jeu 1",
      screen: "names",
    };
    render(<App opening={Promise.resolve(server.session)} />);
    expect(
      await screen.findByText(/« Chercher les noms » le fait/),
    ).toBeVisible();
    expect(screen.getByText(/reviens au terminal et appuie/)).toBeVisible();
  });
});
