import { suite } from "./spec";
import { publicationCases } from "./publication-cases";
const { it, expect } = suite("publication.test.ts");
publicationCases(it, (actual, expected) => expect(actual).toEqual(expected));
