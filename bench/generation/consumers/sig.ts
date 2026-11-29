// The same after the signature edit, shifting the sign by 63.
import { zigzag } from "./coding/varint.ts";
import type { i64, u32 } from "./rs.ts";

console.log(String(zigzag(-2 as unknown as i64, 63 as unknown as u32)));
