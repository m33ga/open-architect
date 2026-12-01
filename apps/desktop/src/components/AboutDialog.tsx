// About Open Architect: the version, the licence and the third party
// notices the installation ships (docs/decisions/0011).

import { useEffect, useState } from "react";
import { type AppInfo, getAppInfo, getLicenceTexts, type LicenceTexts } from "../bridge";
import { Dialog } from "./Dialog";
import { LogoMark } from "./LogoMark";

interface Props {
  onClose: () => void;
}

export const REPOSITORY_URL = "https://github.com/m33ga/open-architect";

type Shown = "none" | "licence" | "thirdParty";

export function AboutDialog({ onClose }: Props) {
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [texts, setTexts] = useState<LicenceTexts | null>(null);
  const [shown, setShown] = useState<Shown>("none");

  useEffect(() => {
    getAppInfo().then(setInfo, () => setInfo(null));
    getLicenceTexts().then(setTexts, () => setTexts({ licence: null, thirdParty: null }));
  }, []);

  const text = shown === "licence" ? texts?.licence : texts?.thirdParty;
  return (
    <Dialog label="About Open Architect" className="dialog--form dialog--about" onClose={onClose}>
      <div className="about__head">
        <LogoMark size={32} />
        <h2 className="dialog__title">Open Architect</h2>
      </div>
      <p className="dialog__text">
        Version {info?.version ?? "unknown"}. An open source UML modeling tool with a built-in MCP
        server, licensed under the Apache License, Version 2.0.
      </p>
      <p className="dialog__text about__source">{REPOSITORY_URL}</p>
      <p className="dialog__text about__note">
        Open Architect is not affiliated with Sparx Systems. "Enterprise Architect" is a trademark
        of Sparx Systems Pty Ltd.
      </p>
      {shown === "none" ? null : (
        // biome-ignore lint/a11y/noNoninteractiveTabindex: the licence text must scroll by keyboard.
        <pre className="about__licence" tabIndex={0}>
          {text ??
            "This copy of Open Architect was not installed by an installer, so the licence files are not next to it. Every installer includes them."}
        </pre>
      )}
      <div className="dialog__buttons">
        <button
          type="button"
          className="button"
          aria-pressed={shown === "licence"}
          onClick={() => setShown(shown === "licence" ? "none" : "licence")}
        >
          Licence
        </button>
        <button
          type="button"
          className="button"
          aria-pressed={shown === "thirdParty"}
          onClick={() => setShown(shown === "thirdParty" ? "none" : "thirdParty")}
        >
          Third Party Notices
        </button>
        <button type="button" className="button button--primary" onClick={onClose}>
          Close
        </button>
      </div>
    </Dialog>
  );
}
