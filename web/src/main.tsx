import { createRoot } from "react-dom/client";
import App from "./app/App";
import { AppProviders } from "./app/providers";
import { applyInitialTheme } from "./components/ThemeToggle";
import "./index.css";

applyInitialTheme();

const rootElement = document.getElementById("root");
if (!rootElement) {
  throw new Error("root element missing from index.html");
}

createRoot(rootElement).render(
  <AppProviders>
    <App />
  </AppProviders>,
);
