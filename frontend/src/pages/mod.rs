//! Page Components

use leptos::*;
use leptos_meta::*;
use leptos_router::*;

/// Home page with hero and works preview
#[component]
pub fn HomePage() -> impl IntoView {
    view! {
        <Title text="Creative Technologist"/>
        
        <div class="home-page">
            <HeroSection/>
            <WorksPreview/>
            <SkillsMatrix/>
            <LatestTalks/>
        </div>
    }
}

/// Hero section with animation
#[component]
fn HeroSection() -> impl IntoView {
    view! {
        <section class="hero" aria-label="Introduction">
            <div class="hero-content">
                <h1 class="hero-title">
                    <span class="gradient-text">"Stüssy Senik"</span>
                </h1>
                <p class="hero-subtitle">
                    "Creative Technologist & Design Engineer"
                </p>
                <p class="hero-description">
                    "Building the future of visual interaction through 
                     AI/ML, computer graphics, and real-time systems."
                </p>
                <div class="hero-cta">
                    <a href="/works" class="btn btn-primary">
                        "View Work"
                    </a>
                    <a href="/cv" class="btn btn-secondary">
                        "View CV"
                    </a>
                </div>
            </div>
            <div class="hero-visual" aria-hidden="true">
                <canvas id="hero-canvas"></canvas>
            </div>
        </section>
    }
}

/// Works preview section
#[component]
fn WorksPreview() -> impl IntoView {
    view! {
        <section class="works-preview" aria-labelledby="works-heading">
            <h2 id="works-heading" class="section-title">"Selected Work"</h2>
            <div class="works-grid">
                <WorkCard 
                    title="AI-Powered Creative Tools"
                    category="Machine Learning"
                    year="2024"
                    image="/images/work-ai.jpg"
                />
                <WorkCard 
                    title="Real-time Rendering Engine"
                    category="Computer Graphics"
                    year="2024"
                    image="/images/work-render.jpg"
                />
                <WorkCard 
                    title="Mobile AR Experience"
                    category="Augmented Reality"
                    year="2023"
                    image="/images/work-ar.jpg"
                />
            </div>
            <a href="/works" class="section-link">
                "View all work →"
            </a>
        </section>
    }
}

/// Work card component
#[component]
fn WorkCard(
    #[prop(into)] title: String,
    #[prop(into)] category: String,
    #[prop(into)] year: String,
    #[prop(into)] image: String,
) -> impl IntoView {
    view! {
        <article class="work-card">
            <div class="work-image">
                <img src=image alt=format!("{} project preview", title)/>
            </div>
            <div class="work-info">
                <span class="work-category">{category}</span>
                <h3 class="work-title">{title}</h3>
                <span class="work-year">{year}</span>
            </div>
        </article>
    }
}

/// Skills matrix (NASA-style)
#[component]
fn SkillsMatrix() -> impl IntoView {
    view! {
        <section class="skills-matrix" aria-labelledby="skills-heading">
            <h2 id="skills-heading" class="section-title">"Technical Expertise"</h2>
            <div class="skills-grid">
                <SkillCategory 
                    title="Design"
                    skills=vec![
                        ("Motion Design", 0.85),
                        ("UX & Product", 0.75),
                        ("Visual Design", 0.90),
                        ("Sound Design", 0.70),
                    ]
                />
                <SkillCategory 
                    title="Technology"
                    skills=vec![
                        ("WebGPU & WASM", 0.80),
                        ("Three.js & WebGL", 0.85),
                        ("Computer Vision", 0.75),
                        ("Creative Coding", 0.90),
                    ]
                />
                <SkillCategory 
                    title="Art"
                    skills=vec![
                        ("Art Direction", 0.85),
                        ("Filmmaking", 0.80),
                        ("Lighting Design", 0.75),
                        ("Illustration", 0.70),
                    ]
                />
            </div>
        </section>
    }
}

#[component]
fn SkillCategory(
    #[prop(into)] title: String,
    skills: Vec<(&'static str, f32)>,
) -> impl IntoView {
    view! {
        <div class="skill-category">
            <h3 class="skill-category-title">{title}</h3>
            <ul class="skill-list">
                {skills.into_iter().map(|(name, level)| view! {
                    <li class="skill-item">
                        <span class="skill-name">{name}</span>
                        <div class="skill-bar" role="img" aria-label=format!("{} proficiency {}%", name, (level * 100.0) as i32)>
                            <div 
                                class="skill-fill" 
                                style=format!("width: {}%", level * 100.0)
                            />
                        </div>
                    </li>
                }).collect::<Vec<_>>()}
            </ul>
        </div>
    }
}

/// Latest talks section
#[component]
fn LatestTalks() -> impl IntoView {
    view! {
        <section class="latest-talks" aria-labelledby="talks-heading">
            <h2 id="talks-heading" class="section-title">"Recent Talks"</h2>
            <div class="talks-list">
                <TalkItem 
                    title="WebGPU and the Future of Web Graphics"
                    venue="WebGPU Summit 2024"
                    date="March 2024"
                />
                <TalkItem 
                    title="Real-time ML in the Browser"
                    venue="AI Engineer Summit"
                    date="January 2024"
                />
            </div>
        </section>
    }
}

#[component]
fn TalkItem(
    #[prop(into)] title: String,
    #[prop(into)] venue: String,
    #[prop(into)] date: String,
) -> impl IntoView {
    view! {
        <article class="talk-item">
            <h3 class="talk-title">{title}</h3>
            <p class="talk-meta">
                {venue} " • " {date}
            </p>
        </article>
    }
}

/// Works page
#[component]
pub fn WorksPage() -> impl IntoView {
    view! {
        <Title text="Work"/>
        <div class="works-page">
            <h1>"Selected Projects"</h1>
            <p>"A collection of work across AI/ML, computer graphics, and interactive systems."</p>
        </div>
    }
}

/// CV page
#[component]
pub fn CvPage() -> impl IntoView {
    view! {
        <Title text="CV"/>
        <div class="cv-page">
            <h1>"Curriculum Vitae"</h1>
            <CvTimeline/>
        </div>
    }
}

#[component]
fn CvTimeline() -> impl IntoView {
    view! {
        <div class="cv-timeline">
            <CvEntry 
                year="2023-Present"
                title="Senior Creative Technologist"
                company="Independent"
                description="Building AI-powered creative tools and real-time rendering systems."
            />
            <CvEntry 
                year="2020-2023"
                title="Design Engineer"
                company="Tech Startup"
                description="Led design systems and interactive experiences."
            />
        </div>
    }
}

#[component]
fn CvEntry(
    #[prop(into)] year: String,
    #[prop(into)] title: String,
    #[prop(into)] company: String,
    #[prop(into)] description: String,
) -> impl IntoView {
    view! {
        <div class="cv-entry">
            <span class="cv-year">{year}</span>
            <div class="cv-content">
                <h3 class="cv-title">{title}</h3>
                <span class="cv-company">{company}</span>
                <p class="cv-description">{description}</p>
            </div>
        </div>
    }
}

/// Academia page
#[component]
pub fn AcademiaPage() -> impl IntoView {
    view! {
        <Title text="Academia"/>
        <div class="academia-page">
            <h1>"Research & Academia"</h1>
            <p>"Publications, research projects, and academic collaborations."</p>
        </div>
    }
}

/// Talks page
#[component]
pub fn TalksPage() -> impl IntoView {
    view! {
        <Title text="Talks"/>
        <div class="talks-page">
            <h1>"Speaking & Workshops"</h1>
        </div>
    }
}

/// Labs page
#[component]
pub fn LabsPage() -> impl IntoView {
    view! {
        <Title text="Labs"/>
        <div class="labs-page">
            <h1>"Experiments"</h1>
            <p>"Playground for new technologies and concepts."</p>
        </div>
    }
}

/// Process page
#[component]
pub fn ProcessPage() -> impl IntoView {
    view! {
        <Title text="Process"/>
        <div class="process-page">
            <h1>"Design Process"</h1>
            <p>"How I approach creative technology projects."</p>
        </div>
    }
}

/// Blog page
#[component]
pub fn BlogPage() -> impl IntoView {
    view! {
        <Title text="Blog"/>
        <div class="blog-page">
            <h1>"Writing"</h1>
        </div>
    }
}

/// Admin page with Carbon Design System
#[component]
pub fn AdminPage() -> impl IntoView {
    view! {
        <Title text="Admin"/>
        <div class="admin-page">
            <h1>"Content Management"</h1>
            <AdminPanel/>
        </div>
    }
}

#[component]
fn AdminPanel() -> impl IntoView {
    let (active_tab, set_active_tab) = create_signal("content");
    
    view! {
        <div class="admin-panel">
            <nav class="admin-nav" aria-label="Admin navigation">
                <button 
                    class=move || if active_tab.get() == "content" { "active" } else { "" }
                    on:click=move |_| set_active_tab.set("content")
                >
                    "Content"
                </button>
                <button 
                    class=move || if active_tab.get() == "sections" { "active" } else { "" }
                    on:click=move |_| set_active_tab.set("sections")
                >
                    "Sections"
                </button>
                <button 
                    class=move || if active_tab.get() == "settings" { "active" } else { "" }
                    on:click=move |_| set_active_tab.set("settings")
                >
                    "Settings"
                </button>
            </nav>
            
            <div class="admin-content">
                {move || match active_tab.get() {
                    "content" => view! { <ContentManager/> },
                    "sections" => view! { <SectionManager/> },
                    "settings" => view! { <SettingsManager/> },
                    _ => view! { <p>"Select a tab"</p> },
                }}
            </div>
        </div>
    }
}

#[component]
fn ContentManager() -> impl IntoView {
    view! {
        <div class="content-manager">
            <h2>"Content Items"</h2>
            <table class="data-table">
                <thead>
                    <tr>
                        <th>"Title"</th>
                        <th>"Section"</th>
                        <th>"Status"</th>
                        <th>"Actions"</th>
                    </tr>
                </thead>
                <tbody>
                    <tr>
                        <td>"AI Creative Tools"</td>
                        <td>"Works"</td>
                        <td><span class="badge badge-success">"Published"</span></td>
                        <td>
                            <button class="btn btn-sm">"Edit"</button>
                        </td>
                    </tr>
                </tbody>
            </table>
        </div>
    }
}

#[component]
fn SectionManager() -> impl IntoView {
    view! {
        <div class="section-manager">
            <h2>"Section Order"</h2>
            <p>"Drag to reorder sections on the home page."</p>
            <ul class="section-list">
                <li class="section-item">
                    <span class="drag-handle">"⋮⋮"</span>
                    <span>"Hero"</span>
                    <label class="toggle">
                        <input type="checkbox" checked/>
                        <span class="toggle-slider"></span>
                    </label>
                </li>
                <li class="section-item">
                    <span class="drag-handle">"⋮⋮"</span>
                    <span>"Works Grid"</span>
                    <label class="toggle">
                        <input type="checkbox" checked/>
                        <span class="toggle-slider"></span>
                    </label>
                </li>
            </ul>
        </div>
    }
}

#[component]
fn SettingsManager() -> impl IntoView {
    let (engine, set_engine) = create_signal("animejs");
    let (gpu, set_gpu) = create_signal(true);
    
    view! {
        <div class="settings-manager">
            <h2>"Animation Settings"</h2>
            
            <div class="form-group">
                <label for="animation-engine">"Animation Engine"</label>
                <select 
                    id="animation-engine"
                    prop:value=engine
                    on:change=move |e| set_engine.set(event_target_value(&e))
                >
                    <option value="animejs">"Anime.js"</option>
                    <option value="gsap">"GSAP"</option>
                </select>
            </div>
            
            <div class="form-group">
                <label class="checkbox-label">
                    <input 
                        type="checkbox" 
                        prop:checked=gpu
                        on:change=move |e| set_gpu.set(event_target_checked(&e))
                    />
                    "Enable GPU acceleration"
                </label>
            </div>
            
            <button class="btn btn-primary" on:click=move |_| {
                // Save settings
            }>
                "Save Settings"
            </button>
        </div>
    }
}

fn event_target_value(e: &leptos::ev::Event) -> String {
    e.target()
        .map(|t| t.value_of().as_string().unwrap_or_default())
        .unwrap_or_default()
}

fn event_target_checked(e: &leptos::ev::Event) -> bool {
    e.target()
        .map(|t| js_sys::Reflect::get(&t, &"checked".into()).ok())
        .flatten()
        .map(|v| v.as_bool().unwrap_or(false))
        .unwrap_or(false)
}

/// 404 Not Found page
#[component]
pub fn NotFound() -> impl IntoView {
    view! {
        <Title text="Page Not Found"/>
        <div class="not-found">
            <h1>"404"</h1>
            <p>"Page not found"</p>
            <a href="/" class="btn btn-primary">"Go Home"</a>
        </div>
    }
}
