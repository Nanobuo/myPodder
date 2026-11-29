import { mount } from "svelte";
import "./lib/platform.ts";
import "./app.css";
import "./ios.css";
import App from "./App.svelte";

export default mount(App, { target: document.getElementById("app")! });
