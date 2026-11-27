import { describe, it, expect, jest } from "@jest/globals";
import { log } from "..";

jest.spyOn(global.console, "log");

describe("@repo/logger", () => {
  it("prints a message", () => {
    log("hello");
    // eslint-disable-next-line no-console -- testing console
    expect(console.log).toHaveBeenCalledWith("LOGGER: ", "hello");
  });

  it("passes unless the fixture asks it to fail", () => {
    expect(process.env.FIXTURE_FAIL).not.toBe("true");
  });
});
