declare const brand: unique symbol;
export type Offset = number & { readonly [brand]: true };
export declare class Bytes { #private; private constructor(); at(index: number): number; }
export declare function bytesRead(b: Bytes, offset: Offset): number;
