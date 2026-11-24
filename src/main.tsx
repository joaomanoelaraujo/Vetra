import { getCurrentWindow } from "@tauri-apps/api/window";
import React from "react";
import ReactDOM from "react-dom/client";
import { HashRouter } from "react-router-dom";
import App from "./App";
import { FlyoutApp } from "./FlyoutApp";
import { WidgetApp } from "./WidgetApp";
import "./styles/global.css";

const windowLabel = getCurrentWindow().label;

if (windowLabel === "widget") {
  document.body.classList.add("widget-window");
}

function Root() {
  switch (windowLabel) {
    case "flyout":
      return <FlyoutApp />;
    case "widget":
      return <WidgetApp />;
    default:
      return (
        <HashRouter>
          <App />
        </HashRouter>
      );
  }
}

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <Root />
  </React.StrictMode>,
);
