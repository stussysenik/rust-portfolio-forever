# Accessibility Compliance Guide

> **GOV.UK Design System + WCAG 2.2 AA + Google Lighthouse 100**

## Standards Compliance

### GOV.UK Design System Principles
- **Start with user needs**: Research and test with real users
- **Do the hard work to make it simple**: Hide complexity
- **Design with data**: Measure and iterate
- **Iterate. Then iterate again**: Continuous improvement
- **Build for inclusion**: Accessible to everyone
- **Understand context**: Where and how services are used
- **Build digital services, not websites**: End-to-end experiences
- **Be consistent, not uniform**: Patterns over pages
- **Make things open**: Share learning

### WCAG 2.2 AA Requirements

| Principle | Requirement | Implementation |
|-----------|-------------|----------------|
| **Perceivable** | Text alternatives for images | All images have alt text, decorative images marked |
| | Captions/transcripts | Video content has captions |
| | Color not sole means | Information conveyed by pattern, text, or icon |
| | Resizable text | 200% zoom without horizontal scroll |
| | Contrast ratios | 4.5:1 normal text, 3:1 large text, 3:1 UI components |
| **Operable** | Keyboard accessible | All functionality available via keyboard |
| | No keyboard traps | Focus can be moved away from all components |
| | Skip links | "Skip to main content" link present |
| | Focus visible | Clear 3:1 contrast focus indicators |
| | Adjustable timing | Users can extend or disable time limits |
| | No flashing content | Nothing flashes more than 3 times per second |
| | Page titles | Descriptive, unique page titles |
| | Link purpose clear | Links make sense out of context |
| **Understandable** | Readable language | Plain English, reading age 9-12 years |
| | Predictable navigation | Consistent navigation patterns |
| | Error identification | Clear error messages with suggestions |
| | Error prevention | Confirm or reverse destructive actions |
| **Robust** | Valid markup | Passes HTML validation |
| | Name, role, value | ARIA attributes used correctly |
| | Status messages | Status announced to screen readers |

## Implementation Patterns

### 1. Semantic HTML Structure

```html
<!-- GOV.UK-style page structure -->
<body>
  <!-- Skip link for keyboard users -->
  <a href="#main-content" class="govuk-skip-link">
    Skip to main content
  </a>
  
  <header role="banner">
    <nav aria-label="Main navigation">
      <!-- Navigation -->
    </nav>
  </header>
  
  <main id="main-content" role="main" tabindex="-1">
    <!-- Page content -->
  </main>
  
  <footer role="contentinfo">
    <!-- Footer content -->
  </footer>
</body>
```

### 2. Accessible Components

#### Buttons
```html
<!-- Primary action -->
<button 
  type="button"
  class="govuk-button"
  data-module="govuk-button"
  aria-describedby="hint-text"
>
  Save and continue
</button>
<span id="hint-text" class="govuk-visually-hidden">
  This will save your progress
</span>

<!-- With loading state -->
<button 
  type="submit"
  class="govuk-button"
  aria-live="polite"
  data-prevent-double-click="true"
>
  <span class="govuk-button__text">Submit</span>
  <span class="govuk-visually-hidden">, processing</span>
</button>
```

#### Form Inputs
```html
<div class="govuk-form-group">
  <label class="govuk-label" for="email">
    Email address
  </label>
  <div id="email-hint" class="govuk-hint">
    We'll only use this to send you a receipt
  </div>
  <input 
    class="govuk-input"
    id="email"
    name="email"
    type="email"
    aria-describedby="email-hint"
    autocomplete="email"
    required
  >
</div>
```

#### Error Messages
```html
<div class="govuk-error-summary" role="alert" aria-labelledby="error-summary-title" tabindex="-1">
  <h2 class="govuk-error-summary__title" id="error-summary-title">
    There is a problem
  </h2>
  <div class="govuk-error-summary__body">
    <ul class="govuk-list govuk-error-summary__list">
      <li>
        <a href="#email">Enter an email address in the correct format</a>
      </li>
    </ul>
  </div>
</div>

<div class="govuk-form-group govuk-form-group--error">
  <label class="govuk-label" for="email">
    Email address
  </label>
  <p id="email-error" class="govuk-error-message">
    <span class="govuk-visually-hidden">Error:</span> 
    Enter an email address in the correct format
  </p>
  <input 
    class="govuk-input govuk-input--error"
    id="email"
    name="email"
    type="email"
    aria-describedby="email-error"
    aria-invalid="true"
  >
</div>
```

### 3. Focus Management

```scss
// GOV.UK focus style - high visibility yellow
:root {
  --govuk-focus-colour: #ffdd00;
  --govuk-focus-text-colour: #0b0c0c;
}

// Focus visible styles
*:focus-visible {
  outline: 3px solid var(--govuk-focus-colour);
  outline-offset: 0;
  box-shadow: inset 0 0 0 2px var(--govuk-focus-text-colour);
}

// Skip link styles
.govuk-skip-link {
  position: absolute;
  width: 1px;
  height: 1px;
  margin: 0;
  overflow: hidden;
  clip: rect(0 0 0 0);
  clip-path: inset(50%);
  white-space: nowrap;
  
  &:focus {
    position: static;
    width: auto;
    height: auto;
    margin: inherit;
    overflow: visible;
    clip: auto;
    clip-path: none;
    white-space: inherit;
  }
}
```

### 4. Screen Reader Support

```scss
// Visually hidden but available to screen readers
.govuk-visually-hidden {
  position: absolute;
  width: 1px;
  height: 1px;
  margin: -1px;
  padding: 0;
  overflow: hidden;
  clip: rect(0 0 0 0);
  clip-path: inset(50%);
  border: 0;
  white-space: nowrap;
}

// Announce changes to screen readers
.govuk-visually-hidden--status {
  position: absolute;
  left: -10000px;
  width: 1px;
  height: 1px;
  overflow: hidden;
}
```

### 5. Animation Accessibility

```javascript
// Respect prefers-reduced-motion
const prefersReducedMotion = window.matchMedia(
  '(prefers-reduced-motion: reduce)'
).matches;

// Animation engine with accessibility support
class AccessibleAnimationEngine {
  constructor() {
    this.reducedMotion = this.checkReducedMotion();
    this.setupListener();
  }
  
  checkReducedMotion() {
    return window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  }
  
  setupListener() {
    window.matchMedia('(prefers-reduced-motion: reduce)')
      .addEventListener('change', (e) => {
        this.reducedMotion = e.matches;
        this.updateAnimations();
      });
  }
  
  animate(element, properties, options = {}) {
    if (this.reducedMotion) {
      // Instant transition for reduced motion
      Object.assign(element.style, properties);
      return Promise.resolve();
    }
    
    // Normal animation
    return this.engine.animate(element, properties, {
      ...options,
      duration: options.duration || 300
    });
  }
  
  // Stagger animation with reduced motion support
  stagger(elements, animation, options = {}) {
    if (this.reducedMotion) {
      elements.forEach(el => Object.assign(el.style, animation));
      return Promise.resolve();
    }
    
    return this.engine.stagger(elements, animation, options);
  }
}
```

### 6. ARIA Live Regions

```html
<!-- Status announcements -->
<div 
  id="status-region" 
  class="govuk-visually-hidden" 
  role="status" 
  aria-live="polite"
  aria-atomic="true"
></div>

<!-- Alert announcements -->
<div 
  id="alert-region" 
  class="govuk-visually-hidden" 
  role="alert" 
  aria-live="assertive"
  aria-atomic="true"
></div>
```

```javascript
// Announce to screen readers
class Announcer {
  constructor() {
    this.statusRegion = document.getElementById('status-region');
    this.alertRegion = document.getElementById('alert-region');
  }
  
  announce(message, priority = 'polite') {
    const region = priority === 'assertive' 
      ? this.alertRegion 
      : this.statusRegion;
    
    // Clear first to ensure announcement
    region.textContent = '';
    
    // Use timeout to ensure screen reader picks up change
    setTimeout(() => {
      region.textContent = message;
    }, 100);
  }
}
```

### 7. Color Contrast Compliance

```scss
// WCAG 2.2 AA compliant color palette
:root {
  // Text colours - all 4.5:1+ on white
  --text-primary: #0b0c0c;        // Black on white = 19.5:1
  --text-secondary: #505a5f;      // Grey on white = 7.4:1
  --text-link: #1d70b8;           // Blue on white = 4.6:1
  --text-link-hover: #003078;     // Dark blue on white = 11.8:1
  --text-link-visited: #4c2c92;   // Purple on white = 8.6:1
  
  // Background colours
  --background-white: #ffffff;
  --background-grey: #f3f2f1;
  --background-dark: #0b0c0c;
  
  // Border colours - 3:1 minimum
  --border-input: #0b0c0c;        // 19.5:1 on white
  --border-focus: #ffdd00;        // Focus indicator
  --border-error: #d4351c;        // Error state
  
  // Brand/Accent - maintain contrast
  --brand-primary: #1d70b8;
  --brand-hover: #003078;
}

// High contrast mode support
@media (prefers-contrast: more) {
  :root {
    --border-input: #000000;
    --text-primary: #000000;
  }
}
```

## Testing Checklist

### Automated Testing
- [ ] axe-core passes with 0 violations
- [ ] Lighthouse accessibility score 100
- [ ] WAVE tool shows 0 errors
- [ ] Valid HTML5 markup
- [ ] Valid ARIA usage

### Manual Testing
- [ ] Keyboard navigation works throughout
- [ ] Focus indicators visible on all interactive elements
- [ ] Skip link works and is visible on focus
- [ ] Screen reader announces content correctly
- [ ] Color contrast meets WCAG AA
- [ ] Content readable at 200% zoom
- [ ] No keyboard traps
- [ ] Form errors clearly associated with fields
- [ ] Page titles descriptive and unique
- [ ] Link text makes sense out of context

### Screen Reader Testing
Test with at least one of:
- NVDA (Windows) - free
- JAWS (Windows) - industry standard
- VoiceOver (macOS/iOS) - built-in
- TalkBack (Android) - built-in

### Assistive Technology Testing
- [ ] Keyboard only navigation
- [ ] ZoomText or similar magnification
- [ ] Voice control (Dragon, Windows Speech)
- [ ] Switch access

## Resources

- [GOV.UK Design System](https://design-system.service.gov.uk/)
- [WCAG 2.2 Guidelines](https://www.w3.org/WAI/WCAG22/quickref/)
- [WebAIM Contrast Checker](https://webaim.org/resources/contrastchecker/)
- [axe DevTools](https://www.deque.com/axe/)
- [Lighthouse](https://developers.google.com/web/tools/lighthouse)
- [WAVE](https://wave.webaim.org/)
