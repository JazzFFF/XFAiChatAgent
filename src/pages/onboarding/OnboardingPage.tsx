import { Link } from "react-router-dom";
import { usePrefs } from "../../app/PrefsContext";
import { markOnboardingSkipped } from "../../app/RequireProvider";

export function OnboardingPage() {
  const { messages: m } = usePrefs();

  return (
    <div className="content">
      <div className="hero-empty">
        <div className="brand-mark hero-mark" aria-hidden />
        <h1>{m.pages.onboardingTitle}</h1>
        <p>{m.pages.onboardingLead}</p>
        <ul className="steps">
          <li>
            <span className="n">1</span>
            <div>
              <strong>{m.pages.onboardingStep1Title}</strong>
              <br />
              <span className="step-desc">{m.pages.onboardingStep1Desc}</span>
            </div>
          </li>
          <li>
            <span className="n">2</span>
            <div>
              <strong>{m.pages.onboardingStep2Title}</strong>
              <br />
              <span className="step-desc">{m.pages.onboardingStep2Desc}</span>
            </div>
          </li>
          <li>
            <span className="n">3</span>
            <div>
              <strong>{m.pages.onboardingStep3Title}</strong>
              <br />
              <span className="step-desc">{m.pages.onboardingStep3Desc}</span>
            </div>
          </li>
        </ul>
        <div className="hero-actions">
          <Link className="btn primary" to="/models">
            {m.pages.onboardingCta}
          </Link>
          <Link
            className="btn"
            to="/"
            onClick={() => markOnboardingSkipped()}
          >
            {m.pages.onboardingLater}
          </Link>
        </div>
        <p className="hero-foot">{m.pages.onboardingFoot}</p>
      </div>
    </div>
  );
}
