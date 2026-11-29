// Prints moq-net's translated zigzag of -2.
import { zigzag } from "./coding/varint.ts";
import type { i64 } from "./rs.ts";

console.log(String(zigzag(-2 as unknown as i64)));
