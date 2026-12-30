import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";

// These match the structs in src-tauri/src/dataset.rs.
interface GdalInfo {
  version: string;
  formats: string[];
}

interface DatasetInfo {
  format: string;
  raster: { width: number; height: number; bands: number; crs: string | null } | null;
  layers: { name: string; geometry: string; features: number; crs: string | null }[];
}

const gdal = document.querySelector<HTMLElement>("#gdal")!;
const result = document.querySelector<HTMLElement>("#result")!;

document.querySelector("#open")!.addEventListener("click", async () => {
  const path = await open({ title: "Choose a raster or vector file" });
  if (path) await showFile(path);
});

document.querySelector("#web")!.addEventListener("submit", async (event) => {
  event.preventDefault();
  await showFile(document.querySelector<HTMLInputElement>("#address")!.value);
});

const { version, formats } = await invoke<GdalInfo>("gdal_info");
gdal.textContent = `GDAL ${version} is built in and reads ${formats.length} formats.`;

async function showFile(address: string) {
  const heading = element("h2", address.split(/[\\/]/).pop()!);
  result.replaceChildren(heading, element("p", "Opening…"));
  let details;
  try {
    details = table(describe(await invoke<DatasetInfo>("open_dataset", { address })));
  } catch (error) {
    details = element("p", String(error));
  }
  // Another file may have taken its place while this one was opening.
  if (heading.isConnected) result.replaceChildren(heading, details);
}

function describe({ format, raster, layers }: DatasetInfo): [string, string][] {
  const rows: [string, string][] = [["Format", format]];
  if (raster) {
    rows.push(["Size", `${raster.width.toLocaleString()} × ${raster.height.toLocaleString()} pixels`]);
    rows.push(["Bands", String(raster.bands)]);
    rows.push(["Coordinate system", raster.crs ?? "Not set"]);
  }
  for (const { name, geometry, features, crs } of layers) {
    const count = `${features.toLocaleString()} ${features === 1 ? "feature" : "features"}`;
    const shape = geometry === "None" ? "no geometry" : geometry;
    rows.push([name, `${count}, ${shape}, ${crs ?? "no coordinate system"}`]);
  }
  return rows;
}

function table(rows: [string, string][]) {
  const body = document.createElement("table");
  for (const [label, value] of rows) {
    const row = body.insertRow();
    const header = element("th", label);
    header.setAttribute("scope", "row");
    row.append(header, element("td", value));
  }
  return body;
}

/** File names and layer names come from other people, so they go in as text, never as HTML. */
function element(tag: string, text: string) {
  const node = document.createElement(tag);
  node.textContent = text;
  return node;
}
