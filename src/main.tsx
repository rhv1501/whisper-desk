import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "./index.css";
import { App } from "./App";
import { FloatingWidget } from "./components/FloatingWidget";

const isWidget = new URLSearchParams(window.location.search).get("view") === "widget";

createRoot(document.getElementById("root")!).render(
  <StrictMode>{isWidget ? <FloatingWidget /> : <App />}</StrictMode>
);
