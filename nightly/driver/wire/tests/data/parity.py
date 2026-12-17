"""Compare full and public OpenAPI documents after the consumer's publication transforms."""

import json
import sys
from pathlib import Path


def contracts(directory, filename):
    doc = json.loads((directory / filename).read_bytes())
    operations = {(url, verb): op for url, item in doc["paths"].items() for verb, op in item.items()}
    ids = {key: op["operationId"] for key, op in operations.items()}
    if len(set(ids.values())) != len(ids):
        raise ValueError(f"{directory / filename}: duplicate operationId")
    session, bearer, mcp = set(), set(), set()
    for key, op in operations.items():
        security = op.get("security", [])
        if not security or any("session" in req or not req for req in security):
            session.add(ids[key])
        if any("bearer" in req for req in security) or (security and not any(security)):
            bearer.add(ids[key])
        if "security" in op and (any("bearer" in req for req in security) or not any(security)):
            mcp.add(ids[key])
        failure = op["responses"]["default"]["content"]["application/json"]["schema"]
        if failure.get("$ref") != "#/components/schemas/ApiError":
            raise ValueError(f"{directory / filename}: wrong default error on {key}")
    schemas = doc["components"]["schemas"]
    codes = schemas["ApiError"]["properties"]["code"]["x-extensible-enum"]
    if not codes:
        raise ValueError(f"{directory / filename}: no extensible error codes")
    print(directory / filename, len(ids), "operations,", len(schemas), "schemas,", len(doc["webhooks"]),
          "webhooks,", len(session), "session,", len(bearer), "bearer,", len(mcp), "MCP")
    for event, item in doc["webhooks"].items():
        envelope = item["post"]["requestBody"]["content"]["application/json"]["schema"]
        properties = envelope["properties"]
        if properties["type"].get("const") != event or "data" not in properties:
            raise ValueError(f"{directory / filename}: wrong envelope for {event}")
    return {
        "routes": set(ids),
        "operation IDs": ids,
        "credentials": {key: op.get("security") for key, op in operations.items()},
        "success statuses": {
            key: {status for status in op["responses"] if status.startswith("2")}
            for key, op in operations.items()
        },
        "event names": set(doc["webhooks"]),
        "session": session,
        "bearer": bearer,
        "MCP": mcp,
        "error codes": codes,
        "webhooks": doc["webhooks"],
        "schemas": schemas,
        "document": doc,
    }


def compare(reference, candidate):
    failed = []
    for filename in ("openapi.json", "openapi.public.json"):
        old, new = (contracts(directory, filename) for directory in (reference, candidate))
        for field, value in old.items():
            if new[field] != value:
                if isinstance(value, dict):
                    keys = value.keys() | new[field].keys()
                    count = sum(value.get(key) != new[field].get(key) for key in keys)
                    failed.append(f"{filename}: {field} changed on {count} of {len(keys)} entries")
                else:
                    failed.append(f"{filename}: {field} changed")
    if failed:
        raise SystemExit("\n".join(failed))


if __name__ == "__main__":
    reference, candidate = map(Path, sys.argv[1:])
    compare(reference, candidate)
