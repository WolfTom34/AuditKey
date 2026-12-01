import { describe, expect, it } from "vitest";
import { formatReaderAxes } from "./cockpit-app";

describe("T1.1 reader axes", () => {
  it("renders binding, build and encryption profile", () => {
    const text = formatReaderAxes({
      integrity: "VERIFIED",
      identity: "ORGANIZATION_SOFTWARE",
      trust: "TRUSTED",
      time: "TIME_VERIFIED",
      freshness: "168H",
      disclosure: "ENCRYPTED_SECRET",
      recipientBinding: "UNBOUND",
      osBuild: "macOS 27.2.1 (26B131)",
      encryptionProfile: "SECRET-SCRYPT-V1"
    });
    expect(text).toContain("binding=UNBOUND");
    expect(text).toContain("build=macOS 27.2.1 (26B131)");
    expect(text).toContain("profil=SECRET-SCRYPT-V1");
  });
});
