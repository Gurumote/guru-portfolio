use leptos::prelude::*;

fn main() {
    mount_to_body(|| view! { <App /> });
}

#[component]
fn App() -> impl IntoView {
    let (menu_open, set_menu_open) = signal(false);

    view! {
        <header class="site-header">
            <a class="brand" href="#home" aria-label="Guruprasad Mote home">
                <span class="brand-mark">"GM"</span>
                <span>"GURU MOTE"</span>
                <span class="brand-dot"></span>
            </a>
            <button class="menu-toggle" aria-label="Toggle navigation" on:click=move |_| set_menu_open.update(|v| *v = !*v)>
                {move || if menu_open.get() { "CLOSE" } else { "MENU" }}
            </button>
            <nav class:open=move || menu_open.get() aria-label="Main navigation">
                <a href="#about" on:click=move |_| set_menu_open.set(false)>"ABOUT"</a>
                <a href="#work" on:click=move |_| set_menu_open.set(false)>"WORK"</a>
                <a href="#opensource" on:click=move |_| set_menu_open.set(false)>"OPEN SOURCE"</a>
                <a href="#contact" class="nav-contact" on:click=move |_| set_menu_open.set(false)>"LET'S TALK " <span>"↗"</span></a>
            </nav>
        </header>

        <main>
            <section class="hero section-wrap" id="home">
                <div class="hero-copy">
                    <div class="eyebrow"><span class="pulse"></span> "BUILDING SYSTEMS. LEARNING IN PUBLIC."</div>
                    <h1>"I build the " <span class="accent">"systems"</span> <br class="desktop-break"/> "behind the software."</h1>
                    <p class="hero-lede">"I'm Guruprasad — a backend engineer focused on building reliable services, exploring distributed systems, and understanding software from the inside out."</p>
                    <div class="hero-actions">
                        <a class="button button-primary" href="#work">"EXPLORE MY WORK " <span>"↘"</span></a>
                        <a class="text-link" href="https://github.com/Gurumote" target="_blank" rel="noreferrer">"GITHUB " <span>"↗"</span></a>
                    </div>
                    <div class="hero-meta"><span>"BASED IN INDIA"</span><span class="meta-line"></span><span>"BACKEND / SYSTEMS"</span></div>
                </div>
                <div class="hero-art-wrap">
                    <div class="art-topline"><span>"FIG. 001 / THE BUILDER"</span><span>"0xGM"</span></div>
                    <div class="pixel-stage">
                        <div class="stage-grid"></div>
                        <div class="orbit orbit-one"></div><div class="orbit orbit-two"></div>
                        <div class="pixel-avatar" role="img" aria-label="Pixel-art developer at a computer">
                            <div class="avatar-shadow"></div>
                            <div class="avatar-screen"><span>"{ }"</span><i></i><i></i><i></i></div>
                            <div class="avatar-desk"></div>
                            <div class="avatar-body"></div>
                            <div class="avatar-neck"></div>
                            <div class="avatar-head"><span class="hair"></span><span class="face"></span><span class="eye eye-left"></span><span class="eye eye-right"></span></div>
                            <div class="avatar-headphones"></div>
                            <div class="avatar-arm"></div>
                            <div class="avatar-keyboard"></div>
                            <div class="avatar-cup"></div>
                        </div>
                        <span class="float-tag tag-a">"JAVA"</span><span class="float-tag tag-b">"RUST"</span><span class="float-tag tag-c">"SYSTEMS"</span>
                        <span class="cross cross-a">"+"</span><span class="cross cross-b">"+"</span>
                    </div>
                    <div class="art-caption"><span>"CURIOSITY → ENGINEERING"</span><span>"EST. 2023"</span></div>
                </div>
                <a class="scroll-cue" href="#about"><span class="scroll-line"></span> "SCROLL TO EXPLORE"</a>
            </section>

            <section class="intro section-wrap" id="about">
                <div class="section-index"><span>"01"</span> " / ABOUT"</div>
                <div class="intro-content">
                    <p class="section-kicker">"A LITTLE CONTEXT"</p>
                    <h2>"Engineering is more than making it work. It's understanding " <span class="muted">"why it works."</span></h2>
                    <div class="intro-bottom">
                        <p>"I work primarily with Java and Spring Boot, building APIs and backend features that handle real-time communication, data access, and concurrent workloads. Outside feature work, I contribute to open-source projects and keep digging into the fundamentals: networking, concurrency, performance, and system design."</p>
                        <div class="fact-stack">
                            <div><span>"CURRENT FOCUS"</span><strong>"Backend & Distributed Systems"</strong></div>
                            <div><span>"ALSO EXPLORING"</span><strong>"Rust · AI Infrastructure"</strong></div>
                            <div><span>"EDUCATION"</span><strong>"B.Tech · CS & Business Systems"</strong></div>
                        </div>
                    </div>
                </div>
            </section>

            <section class="work-section" id="work">
                <div class="section-wrap">
                    <div class="section-heading"><div><div class="section-index"><span>"02"</span> " / SELECTED WORK"</div><h2>"Things I've " <span class="accent">"built."</span></h2></div><p>"A selection of backend projects and engineering work. I care about the decisions beneath the interface."</p></div>
                    <div class="project-grid">
                        <article class="project-card project-featured">
                            <div class="project-visual visual-debate"><span class="visual-label">"01 / REAL-TIME COMMUNICATION"</span><div class="chat-window"><div class="chat-bar"><i></i><i></i><i></i><b>"debate-room"</b></div><div class="chat-row"><span class="chat-avatar ca-one">"A"</span><span class="chat-bubble">"I see your point..."</span></div><div class="chat-row right"><span class="chat-bubble">"Let's break that down."</span><span class="chat-avatar ca-two">"G"</span></div><div class="chat-input">"Message the room..." <span>"↗"</span></div></div></div>
                            <div class="project-info"><div><span class="project-type">"PERSONAL PROJECT · JAVA"</span><h3>"DebateAI"</h3><p>"A platform for short, friendly debates that help people connect. Built around real-time chat, team rooms, and video sessions."</p><div class="chips"><span>"Spring Boot"</span><span>"WebSockets"</span><span>"RabbitMQ"</span><span>"Redis"</span><span>"LiveKit"</span></div></div><a class="project-arrow" href="https://github.com/Gurumote/DebateAi-Backend" target="_blank" rel="noreferrer" aria-label="View DebateAI source">"↗"</a></div>
                        </article>
                        <article class="project-card">
                            <div class="project-visual visual-auction"><span class="visual-label">"02 / CONCURRENT SYSTEMS"</span><div class="auction-card"><span>"LIVE AUCTION"</span><strong>"₹ 1,24,500"</strong><small>"CURRENT HIGHEST BID"</small><div class="bid-bars"><i></i><i></i><i></i><i></i><i></i><i></i><i></i><i></i><i></i><i></i><i></i><i></i></div><div class="auction-foot"><span>"BIDDING OPEN"</span><span>"● LIVE"</span></div></div></div>
                            <div class="project-info"><div><span class="project-type">"PERSONAL PROJECT · FULL STACK"</span><h3>"Bike Auction"</h3><p>"A marketplace concept with real-time bidding, live updates, and backend coordination for concurrent bids."</p><div class="chips"><span>"Spring Boot"</span><span>"React"</span><span>"Redis"</span><span>"WebSocket"</span></div></div><a class="project-arrow" href="https://github.com/Gurumote/BIkeAuction" target="_blank" rel="noreferrer" aria-label="View Bike Auction source">"↗"</a></div>
                        </article>
                        <article class="project-card">
                            <div class="project-visual visual-knock"><span class="visual-label">"03 / BACKEND ENGINEERING"</span><div class="otp-panel"><span>"VERIFY ACCESS"</span><div class="otp-digits"><b>"•"</b><b>"•"</b><b>"•"</b><b>"•"</b><b>"•"</b><b>"•"</b></div><small>"REQUEST → PENDING → VERIFIED"</small><div class="otp-track"><i></i></div></div></div>
                            <div class="project-info"><div><span class="project-type">"PERSONAL PROJECT · JAVA"</span><h3>"KnockKnock OTP"</h3><p>"An OTP verification service exploring expiry, retry limits, resend tracking, and concurrent dispatch across multiple servers."</p><div class="chips"><span>"Spring Boot"</span><span>"MySQL"</span><span>"Concurrency"</span><span>"REST"</span></div></div><a class="project-arrow" href="https://github.com/Gurumote" target="_blank" rel="noreferrer" aria-label="View GitHub profile">"↗"</a></div>
                        </article>
                    </div>
                </div>
            </section>

            <section class="opensource section-wrap" id="opensource">
                <div class="section-index"><span>"03"</span> " / OPEN SOURCE"</div>
                <div class="open-content"><div><p class="section-kicker">"BEYOND MY OWN REPOS"</p><h2>"I learn by reading, fixing, and contributing to " <span class="muted">"real codebases."</span></h2><p class="open-lede">"Contributing to established projects has helped me understand unfamiliar code, trace bugs across layers, and make focused changes with tests."</p></div>
                    <div class="contrib-list">
                        <a href="https://github.com/ClickHouse/clickhouse-java" target="_blank" rel="noreferrer"><span class="contrib-number">"01"</span><span><strong>"ClickHouse Java Client"</strong><small>"HTTP header validation and client-side correctness fixes"</small></span><span class="contrib-arrow">"↗"</span></a>
                        <a href="https://github.com/dbeaver/dbeaver" target="_blank" rel="noreferrer"><span class="contrib-number">"02"</span><span><strong>"DBeaver"</strong><small>"ERD editor loading and adapter-context improvements"</small></span><span class="contrib-arrow">"↗"</span></a>
                        <a href="https://github.com/jbangdev/jbang" target="_blank" rel="noreferrer"><span class="contrib-number">"03"</span><span><strong>"JBang"</strong><small>"Native build argument forwarding"</small></span><span class="contrib-arrow">"↗"</span></a>
                        <a href="https://github.com/" target="_blank" rel="noreferrer"><span class="contrib-number">"04"</span><span><strong>"Endive & ComicXD"</strong><small>"Resource retention and pagination bug fixes"</small></span><span class="contrib-arrow">"↗"</span></a>
                    </div>
                </div>
            </section>

            <section class="stack-section">
                <div class="section-wrap"><div class="section-index"><span>"04"</span> " / TOOLKIT"</div><div class="section-heading stack-heading"><div><p class="section-kicker">"TOOLS I REACH FOR"</p><h2>"My engineering " <span class="accent">"toolkit."</span></h2></div><p>"A practical snapshot of the tools I've used. Not a proficiency scoreboard."</p></div>
                    <div class="stack-grid"><div class="stack-group"><span>"01 — LANGUAGES"</span><div class="stack-items"><b>"Java"</b><b>"SQL"</b><b>"Python"</b><b class="learning">"Rust · learning"</b><b>"JavaScript"</b></div></div><div class="stack-group"><span>"02 — BACKEND"</span><div class="stack-items"><b>"Spring Boot"</b><b>"Hibernate / JPA"</b><b>"REST APIs"</b><b>"WebSockets"</b><b>"JWT / OAuth2"</b></div></div><div class="stack-group"><span>"03 — DATA & MESSAGING"</span><div class="stack-items"><b>"MySQL"</b><b>"MongoDB"</b><b>"Redis"</b><b>"RabbitMQ"</b><b>"ClickHouse"</b></div></div><div class="stack-group"><span>"04 — TOOLS & INTERESTS"</span><div class="stack-items"><b>"Git"</b><b>"Docker"</b><b>"AWS"</b><b>"System Design"</b><b class="learning">"AI Infrastructure · exploring"</b></div></div></div>
                </div>
            </section>

            <section class="contact-section section-wrap" id="contact"><div class="section-index"><span>"05"</span> " / CONTACT"</div><div class="contact-main"><p class="section-kicker">"HAVE A GOOD PROBLEM?"</p><h2>"Let's build something " <span class="accent">"that matters."</span></h2><p>"I'm interested in backend, platform, and systems engineering opportunities, as well as thoughtful open-source collaboration."</p><div class="contact-actions"><a class="button button-primary" href="https://www.linkedin.com/in/guruprasadmote/" target="_blank" rel="noreferrer">"CONNECT ON LINKEDIN " <span>"↗"</span></a><a class="text-link" href="https://github.com/Gurumote" target="_blank" rel="noreferrer">"GITHUB " <span>"↗"</span></a></div></div><div class="contact-aside"><span>"CURRENT STATUS"</span><strong><i class="pulse"></i> "OPEN TO THE RIGHT OPPORTUNITY"</strong><span>"PREFER: BACKEND / SYSTEMS / PLATFORM"</span></div></section>
        </main>
        <footer class="site-footer"><a class="brand" href="#home"><span class="brand-mark">"GM"</span><span>"GURU MOTE"</span></a><span>"DESIGNED & BUILT WITH RUST + LEPTOS"</span><a href="#home">"BACK TO TOP ↑"</a><small>"© 2026 GURUPRASAD MOTE"</small></footer>
    }
}
