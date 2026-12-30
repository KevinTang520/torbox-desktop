import { readFileSync } from "node:fs";

const spec = JSON.parse(readFileSync(new URL("../openapi.json", import.meta.url), "utf8"));
const selected = /^\/v1\/api\/(user\/(me|stats)|queued\/(getqueued|controlqueued)|(torrents|usenet|webdl)\/(mylist|checkcached|createtorrent|createusenetdownload|createwebdownload|controltorrent|controlusenetdownload|controlwebdownload|requestdl))$/;
function describe(schema) {
  if (!schema) return "-";
  if (schema.$ref) {
    const name = schema.$ref.split("/").pop();
    const model = spec.components.schemas[name];
    return name + "(" + Object.keys(model.properties ?? {}).join(", ") + ")";
  }
  return schema.anyOf?.map(describe).join(" | ") ?? schema.type ?? "-";
}
for (const [path, methods] of Object.entries(spec.paths)) {
  if (!selected.test(path)) continue;
  for (const [method, op] of Object.entries(methods)) {
    console.log(method.toUpperCase(), path);
    console.log("  query", (op.parameters ?? []).map(p => p.name + (p.required ? "*" : "")).join(", "));
    for (const [mime, body] of Object.entries(op.requestBody?.content ?? {})) {
      console.log("  body", mime, describe(body.schema));
    }
    console.log("  response", describe(op.responses?.["200"]?.content?.["application/json"]?.schema));
  }
}
