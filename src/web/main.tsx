import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App";
import { openSession } from "./session";
import "./web.css";

// Once, before React: a ticket is worth one session.
const session = openSession();

createRoot(document.getElementById("root") as HTMLElement).render(
  <StrictMode>
    <App opening={session} />
  </StrictMode>,
);
