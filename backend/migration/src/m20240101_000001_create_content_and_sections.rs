//! Migration 0001 — Create all Convex-ported tables plus the generic `content` table.
//!
//! This single migration bootstraps the full Postgres schema for the
//! Convex-to-Axum port. Every table in `portfolio-forever/convex/schema.ts`
//! has a corresponding `Table::create` block here, plus the legacy `content`
//! table (a generic heterogeneous content bucket that pre-dates the port).
//!
//! Conventions:
//! - All primary keys are UUIDs (v4). SeaORM does not generate them — the
//!   application must pass `Uuid::new_v4()` when inserting.
//! - Convex `v.array(...)` and nested `v.object({...})` fields are stored as
//!   JSONB (`json_binary`). Postgres JSONB is indexed and efficiently
//!   queryable; the structured shape is enforced at the application layer.
//! - Convex `v.union(v.literal("a"), v.literal("b"))` is stored as a `String`
//!   column with validation at the application layer.
//! - Timestamps: only the legacy `content` table tracks `created_at` /
//!   `updated_at`. Convex-native tables rely on app-level timestamping only.
//! - Indexes mirror the Convex `.index(...)` declarations and are named
//!   `idx_<table>_<cols>`.
//!
//! When adding new tables: append a `Table::create` block inside `up`, add a
//! matching `drop_table` inside `down` (reverse order), and add a
//! `#[derive(Iden)]` enum at the bottom of this file.

use sea_orm_migration::prelude::*;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20240101_000001_create_content_and_sections"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // ── content ──────────────────────────────────────────────────────
        manager
            .create_table(
                Table::create()
                    .table(Content::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(Content::Id).uuid().not_null().primary_key())
                    .col(ColumnDef::new(Content::Section).string().not_null())
                    .col(ColumnDef::new(Content::Title).string().not_null())
                    .col(ColumnDef::new(Content::Description).text().null())
                    .col(ColumnDef::new(Content::ContentBody).text().null())
                    .col(
                        ColumnDef::new(Content::Media)
                            .json_binary()
                            .not_null()
                            .default(Expr::cust("'[]'::jsonb")),
                    )
                    .col(
                        ColumnDef::new(Content::Metadata)
                            .json_binary()
                            .not_null()
                            .default(Expr::cust("'{}'::jsonb")),
                    )
                    .col(
                        ColumnDef::new(Content::CreatedAt)
                            .timestamp_with_time_zone()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .col(
                        ColumnDef::new(Content::UpdatedAt)
                            .timestamp_with_time_zone()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .col(
                        ColumnDef::new(Content::Published)
                            .boolean()
                            .not_null()
                            .default(false),
                    )
                    .col(
                        ColumnDef::new(Content::Order)
                            .integer()
                            .not_null()
                            .default(0),
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_content_section_order")
                    .table(Content::Table)
                    .col(Content::Section)
                    .col(Content::Order)
                    .to_owned(),
            )
            .await?;

        // ── cv_entries ───────────────────────────────────────────────────
        manager
            .create_table(
                Table::create()
                    .table(CvEntries::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(CvEntries::Id).uuid().not_null().primary_key())
                    .col(ColumnDef::new(CvEntries::EntryType).string().not_null())
                    .col(ColumnDef::new(CvEntries::Title).string().not_null())
                    .col(ColumnDef::new(CvEntries::Organization).string().null())
                    .col(ColumnDef::new(CvEntries::Location).string().null())
                    .col(ColumnDef::new(CvEntries::StartDate).string().not_null())
                    .col(ColumnDef::new(CvEntries::EndDate).string().null())
                    .col(ColumnDef::new(CvEntries::Description).text().null())
                    .col(
                        ColumnDef::new(CvEntries::Highlights)
                            .json_binary()
                            .not_null()
                            .default(Expr::cust("'[]'::jsonb")),
                    )
                    .col(
                        ColumnDef::new(CvEntries::Tools)
                            .json_binary()
                            .not_null()
                            .default(Expr::cust("'[]'::jsonb")),
                    )
                    .col(
                        ColumnDef::new(CvEntries::Collaborators)
                            .json_binary()
                            .not_null()
                            .default(Expr::cust("'[]'::jsonb")),
                    )
                    .col(ColumnDef::new(CvEntries::Url).string().null())
                    .col(ColumnDef::new(CvEntries::Order).integer().not_null().default(0))
                    .col(ColumnDef::new(CvEntries::Visible).boolean().not_null().default(true))
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_cv_entries_type")
                    .table(CvEntries::Table)
                    .col(CvEntries::EntryType)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_cv_entries_type_order")
                    .table(CvEntries::Table)
                    .col(CvEntries::EntryType)
                    .col(CvEntries::Order)
                    .to_owned(),
            )
            .await?;

        // ── cv_languages ─────────────────────────────────────────────────
        manager
            .create_table(
                Table::create()
                    .table(CvLanguages::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(CvLanguages::Id).uuid().not_null().primary_key())
                    .col(ColumnDef::new(CvLanguages::Name).string().not_null())
                    .col(ColumnDef::new(CvLanguages::Level).string().not_null())
                    .col(ColumnDef::new(CvLanguages::Order).integer().not_null().default(0))
                    .col(ColumnDef::new(CvLanguages::Visible).boolean().not_null().default(true))
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_cv_languages_order")
                    .table(CvLanguages::Table)
                    .col(CvLanguages::Order)
                    .to_owned(),
            )
            .await?;

        // ── cv_profile ───────────────────────────────────────────────────
        manager
            .create_table(
                Table::create()
                    .table(CvProfile::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(CvProfile::Id).uuid().not_null().primary_key())
                    .col(ColumnDef::new(CvProfile::Name).string().not_null())
                    .col(ColumnDef::new(CvProfile::JobTitle).string().not_null())
                    .col(ColumnDef::new(CvProfile::Summary).text().not_null())
                    .col(ColumnDef::new(CvProfile::Url).string().not_null())
                    .col(
                        ColumnDef::new(CvProfile::SameAs)
                            .json_binary()
                            .not_null()
                            .default(Expr::cust("'[]'::jsonb")),
                    )
                    .col(
                        ColumnDef::new(CvProfile::KnowsAbout)
                            .json_binary()
                            .not_null()
                            .default(Expr::cust("'[]'::jsonb")),
                    )
                    .col(ColumnDef::new(CvProfile::Taglines).json_binary().null())
                    .col(ColumnDef::new(CvProfile::ShortBio).text().null())
                    .col(ColumnDef::new(CvProfile::Location).string().null())
                    .col(ColumnDef::new(CvProfile::Available).boolean().null())
                    .col(ColumnDef::new(CvProfile::Email).string().null())
                    .col(ColumnDef::new(CvProfile::Edition).string().null())
                    .col(ColumnDef::new(CvProfile::CreatedDate).string().null())
                    .to_owned(),
            )
            .await?;

        // ── cv_sections ──────────────────────────────────────────────────
        manager
            .create_table(
                Table::create()
                    .table(CvSections::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(CvSections::Id).uuid().not_null().primary_key())
                    .col(ColumnDef::new(CvSections::Name).string().not_null())
                    .col(ColumnDef::new(CvSections::EntryType).string().not_null())
                    .col(ColumnDef::new(CvSections::Order).integer().not_null().default(0))
                    .col(ColumnDef::new(CvSections::Visible).boolean().not_null().default(true))
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_cv_sections_order")
                    .table(CvSections::Table)
                    .col(CvSections::Order)
                    .to_owned(),
            )
            .await?;

        // ── academic_entries ─────────────────────────────────────────────
        manager
            .create_table(
                Table::create()
                    .table(AcademicEntries::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(AcademicEntries::Id).uuid().not_null().primary_key())
                    .col(ColumnDef::new(AcademicEntries::Title).string().not_null())
                    .col(ColumnDef::new(AcademicEntries::Authors).string().not_null())
                    .col(ColumnDef::new(AcademicEntries::Venue).string().null())
                    .col(ColumnDef::new(AcademicEntries::Year).integer().not_null())
                    .col(ColumnDef::new(AcademicEntries::Description).text().null())
                    .col(ColumnDef::new(AcademicEntries::ThumbnailUrl).string().null())
                    .col(ColumnDef::new(AcademicEntries::PaperUrl).string().null())
                    .col(ColumnDef::new(AcademicEntries::CodeUrl).string().null())
                    .col(ColumnDef::new(AcademicEntries::DemoUrl).string().null())
                    .col(ColumnDef::new(AcademicEntries::MuxPlaybackId).string().null())
                    .col(ColumnDef::new(AcademicEntries::Order).integer().not_null().default(0))
                    .col(ColumnDef::new(AcademicEntries::Visible).boolean().not_null().default(true))
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_academic_entries_order")
                    .table(AcademicEntries::Table)
                    .col(AcademicEntries::Order)
                    .to_owned(),
            )
            .await?;

        // ── works_entries ────────────────────────────────────────────────
        manager
            .create_table(
                Table::create()
                    .table(WorksEntries::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(WorksEntries::Id).uuid().not_null().primary_key())
                    .col(ColumnDef::new(WorksEntries::Title).string().not_null())
                    .col(ColumnDef::new(WorksEntries::Url).string().not_null())
                    .col(ColumnDef::new(WorksEntries::Category).string().null())
                    .col(ColumnDef::new(WorksEntries::Preview).string().null())
                    .col(ColumnDef::new(WorksEntries::PreviewMode).string().null())
                    .col(ColumnDef::new(WorksEntries::VideoPreview).string().null())
                    .col(ColumnDef::new(WorksEntries::Viewport).integer().null())
                    .col(ColumnDef::new(WorksEntries::Cam).string().null())
                    .col(ColumnDef::new(WorksEntries::ObjectPosition).string().null())
                    .col(ColumnDef::new(WorksEntries::Description).text().null())
                    .col(ColumnDef::new(WorksEntries::Tools).json_binary().null())
                    .col(ColumnDef::new(WorksEntries::Year).integer().null())
                    .col(ColumnDef::new(WorksEntries::Month).integer().null())
                    .col(ColumnDef::new(WorksEntries::Featured).string().null())
                    .col(ColumnDef::new(WorksEntries::MuxPlaybackId).string().null())
                    .col(ColumnDef::new(WorksEntries::FocalX).double().null())
                    .col(ColumnDef::new(WorksEntries::FocalY).double().null())
                    .col(ColumnDef::new(WorksEntries::Zoom).double().null())
                    .col(ColumnDef::new(WorksEntries::Order).integer().not_null().default(0))
                    .col(ColumnDef::new(WorksEntries::Visible).boolean().not_null().default(true))
                    .col(ColumnDef::new(WorksEntries::StyleOverrides).json_binary().null())
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_works_entries_order")
                    .table(WorksEntries::Table)
                    .col(WorksEntries::Order)
                    .to_owned(),
            )
            .await?;

        // ── talks_entries ────────────────────────────────────────────────
        manager
            .create_table(
                Table::create()
                    .table(TalksEntries::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(TalksEntries::Id).uuid().not_null().primary_key())
                    .col(ColumnDef::new(TalksEntries::Title).string().not_null())
                    .col(ColumnDef::new(TalksEntries::EntryType).string().not_null())
                    .col(ColumnDef::new(TalksEntries::Year).integer().not_null())
                    .col(ColumnDef::new(TalksEntries::Month).integer().null())
                    .col(ColumnDef::new(TalksEntries::Description).text().null())
                    .col(ColumnDef::new(TalksEntries::Links).json_binary().null())
                    .col(ColumnDef::new(TalksEntries::Featured).string().null())
                    .col(ColumnDef::new(TalksEntries::Category).string().null())
                    .col(ColumnDef::new(TalksEntries::Order).integer().not_null().default(0))
                    .col(ColumnDef::new(TalksEntries::Visible).boolean().not_null().default(true))
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_talks_entries_order")
                    .table(TalksEntries::Table)
                    .col(TalksEntries::Order)
                    .to_owned(),
            )
            .await?;

        // ── site_config ──────────────────────────────────────────────────
        manager
            .create_table(
                Table::create()
                    .table(SiteConfig::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(SiteConfig::Id).uuid().not_null().primary_key())
                    .col(ColumnDef::new(SiteConfig::Mode).string().not_null().default("one-page"))
                    .col(
                        ColumnDef::new(SiteConfig::SectionOrder)
                            .json_binary()
                            .not_null()
                            .default(Expr::cust("'[]'::jsonb")),
                    )
                    .col(ColumnDef::new(SiteConfig::ParallaxSpeed).double().not_null().default(1.0))
                    .col(ColumnDef::new(SiteConfig::ReaderModeRoute).string().null())
                    .col(ColumnDef::new(SiteConfig::FooterEdition).string().null())
                    .col(ColumnDef::new(SiteConfig::FooterYear).integer().null())
                    .col(ColumnDef::new(SiteConfig::NavMode).string().null())
                    .col(ColumnDef::new(SiteConfig::HeroVisual).string().null())
                    .to_owned(),
            )
            .await?;

        // ── feature_flags ────────────────────────────────────────────────
        manager
            .create_table(
                Table::create()
                    .table(FeatureFlags::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(FeatureFlags::Id).uuid().not_null().primary_key())
                    .col(ColumnDef::new(FeatureFlags::Key).string().not_null())
                    .col(ColumnDef::new(FeatureFlags::Enabled).boolean().not_null().default(false))
                    .col(ColumnDef::new(FeatureFlags::Category).string().not_null())
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_feature_flags_key")
                    .table(FeatureFlags::Table)
                    .col(FeatureFlags::Key)
                    .unique()
                    .to_owned(),
            )
            .await?;

        // ── likes_categories ─────────────────────────────────────────────
        manager
            .create_table(
                Table::create()
                    .table(LikesCategories::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(LikesCategories::Id).uuid().not_null().primary_key())
                    .col(ColumnDef::new(LikesCategories::Title).string().not_null())
                    .col(
                        ColumnDef::new(LikesCategories::Items)
                            .json_binary()
                            .not_null()
                            .default(Expr::cust("'[]'::jsonb")),
                    )
                    .col(ColumnDef::new(LikesCategories::Order).integer().not_null().default(0))
                    .col(ColumnDef::new(LikesCategories::Visible).boolean().not_null().default(true))
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_likes_categories_order")
                    .table(LikesCategories::Table)
                    .col(LikesCategories::Order)
                    .to_owned(),
            )
            .await?;

        // ── process_config ───────────────────────────────────────────────
        manager
            .create_table(
                Table::create()
                    .table(ProcessConfig::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(ProcessConfig::Id).uuid().not_null().primary_key())
                    .col(
                        ColumnDef::new(ProcessConfig::Phases)
                            .json_binary()
                            .not_null()
                            .default(Expr::cust("'[]'::jsonb")),
                    )
                    .col(ColumnDef::new(ProcessConfig::Visible).boolean().not_null().default(true))
                    .to_owned(),
            )
            .await?;

        // ── os_config ────────────────────────────────────────────────────
        manager
            .create_table(
                Table::create()
                    .table(OsConfig::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(OsConfig::Id).uuid().not_null().primary_key())
                    .col(
                        ColumnDef::new(OsConfig::Icons)
                            .json_binary()
                            .not_null()
                            .default(Expr::cust("'[]'::jsonb")),
                    )
                    .col(
                        ColumnDef::new(OsConfig::InitialWindows)
                            .json_binary()
                            .not_null()
                            .default(Expr::cust("'[]'::jsonb")),
                    )
                    .col(ColumnDef::new(OsConfig::DesktopColor).string().null())
                    .col(ColumnDef::new(OsConfig::Visible).boolean().not_null().default(true))
                    .to_owned(),
            )
            .await?;

        // ── gifts_config ─────────────────────────────────────────────────
        manager
            .create_table(
                Table::create()
                    .table(GiftsConfig::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(GiftsConfig::Id).uuid().not_null().primary_key())
                    .col(ColumnDef::new(GiftsConfig::Title).string().not_null())
                    .col(ColumnDef::new(GiftsConfig::Manifesto).text().not_null())
                    .col(ColumnDef::new(GiftsConfig::CallToAction).string().null())
                    .col(ColumnDef::new(GiftsConfig::ContactEmail).string().null())
                    .col(ColumnDef::new(GiftsConfig::Visible).boolean().not_null().default(true))
                    .to_owned(),
            )
            .await?;

        // ── thumbnail_config ─────────────────────────────────────────────
        manager
            .create_table(
                Table::create()
                    .table(ThumbnailConfig::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(ThumbnailConfig::Id).uuid().not_null().primary_key())
                    .col(ColumnDef::new(ThumbnailConfig::Section).string().not_null())
                    .col(ColumnDef::new(ThumbnailConfig::DisplayMode).string().not_null().default("grid"))
                    .col(ColumnDef::new(ThumbnailConfig::Columns).integer().null())
                    .col(ColumnDef::new(ThumbnailConfig::ShowPreview).boolean().not_null().default(true))
                    .col(ColumnDef::new(ThumbnailConfig::PreviewOnHover).boolean().not_null().default(false))
                    .col(ColumnDef::new(ThumbnailConfig::AspectRatio).string().null())
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_thumbnail_config_section")
                    .table(ThumbnailConfig::Table)
                    .col(ThumbnailConfig::Section)
                    .unique()
                    .to_owned(),
            )
            .await?;

        // ── display_config ───────────────────────────────────────────────
        manager
            .create_table(
                Table::create()
                    .table(DisplayConfig::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(DisplayConfig::Id).uuid().not_null().primary_key())
                    .col(ColumnDef::new(DisplayConfig::Section).string().not_null())
                    .col(ColumnDef::new(DisplayConfig::ViewMode).string().not_null().default("grid"))
                    .col(ColumnDef::new(DisplayConfig::AnimationBg).string().not_null().default("none"))
                    .col(ColumnDef::new(DisplayConfig::AnimationSpeed).double().not_null().default(1.0))
                    .col(ColumnDef::new(DisplayConfig::AnimationOpacity).double().not_null().default(0.3))
                    .col(ColumnDef::new(DisplayConfig::Immune).boolean().not_null().default(false))
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_display_config_section")
                    .table(DisplayConfig::Table)
                    .col(DisplayConfig::Section)
                    .unique()
                    .to_owned(),
            )
            .await?;

        // ── hero_config ──────────────────────────────────────────────────
        manager
            .create_table(
                Table::create()
                    .table(HeroConfig::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(HeroConfig::Id).uuid().not_null().primary_key())
                    .col(ColumnDef::new(HeroConfig::ShowVelocity).boolean().null())
                    .col(ColumnDef::new(HeroConfig::ShowAsciiDonut).boolean().null())
                    .col(ColumnDef::new(HeroConfig::ShowAsciiWave).boolean().null())
                    .col(ColumnDef::new(HeroConfig::ShowPixelArt).boolean().null())
                    .col(ColumnDef::new(HeroConfig::Layout).string().null())
                    .col(ColumnDef::new(HeroConfig::AccentColor).string().null())
                    .col(ColumnDef::new(HeroConfig::HeroNameSize).double().null())
                    .col(ColumnDef::new(HeroConfig::HeroNameWeight).double().null())
                    .col(ColumnDef::new(HeroConfig::HeroNameLetterSpacing).double().null())
                    .col(ColumnDef::new(HeroConfig::HeroNameLineHeight).double().null())
                    .col(ColumnDef::new(HeroConfig::HeroNameTextWrap).string().null())
                    .to_owned(),
            )
            .await?;

        // ── gallery_items ────────────────────────────────────────────────
        manager
            .create_table(
                Table::create()
                    .table(GalleryItems::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(GalleryItems::Id).uuid().not_null().primary_key())
                    .col(ColumnDef::new(GalleryItems::Title).string().not_null())
                    .col(ColumnDef::new(GalleryItems::ThumbnailUrl).string().null())
                    .col(ColumnDef::new(GalleryItems::FullUrl).string().null())
                    .col(ColumnDef::new(GalleryItems::Category).json_binary().null())
                    .col(ColumnDef::new(GalleryItems::Year).integer().null())
                    .col(ColumnDef::new(GalleryItems::Description).text().null())
                    .col(ColumnDef::new(GalleryItems::MuxPlaybackId).string().null())
                    .col(ColumnDef::new(GalleryItems::Order).integer().not_null().default(0))
                    .col(ColumnDef::new(GalleryItems::Visible).boolean().not_null().default(true))
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_gallery_items_order")
                    .table(GalleryItems::Table)
                    .col(GalleryItems::Order)
                    .to_owned(),
            )
            .await?;

        // ── minor_entries ────────────────────────────────────────────────
        manager
            .create_table(
                Table::create()
                    .table(MinorEntries::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(MinorEntries::Id).uuid().not_null().primary_key())
                    .col(ColumnDef::new(MinorEntries::Category).string().not_null())
                    .col(ColumnDef::new(MinorEntries::Text).text().not_null())
                    .col(ColumnDef::new(MinorEntries::Year).integer().null())
                    .col(ColumnDef::new(MinorEntries::Note).text().null())
                    .col(ColumnDef::new(MinorEntries::Order).integer().not_null().default(0))
                    .col(ColumnDef::new(MinorEntries::Visible).boolean().not_null().default(true))
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_minor_entries_category_order")
                    .table(MinorEntries::Table)
                    .col(MinorEntries::Category)
                    .col(MinorEntries::Order)
                    .to_owned(),
            )
            .await?;

        // ── lab_entries ──────────────────────────────────────────────────
        manager
            .create_table(
                Table::create()
                    .table(LabEntries::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(LabEntries::Id).uuid().not_null().primary_key())
                    .col(ColumnDef::new(LabEntries::Title).string().not_null())
                    .col(ColumnDef::new(LabEntries::Slug).string().null())
                    .col(ColumnDef::new(LabEntries::Description).text().not_null())
                    .col(ColumnDef::new(LabEntries::Status).string().not_null().default("experimental"))
                    .col(ColumnDef::new(LabEntries::Date).string().not_null())
                    .col(ColumnDef::new(LabEntries::SourceUrl).string().null())
                    .col(ColumnDef::new(LabEntries::EntryPoint).string().null())
                    .col(ColumnDef::new(LabEntries::FallbackImage).string().null())
                    .col(
                        ColumnDef::new(LabEntries::Tags)
                            .json_binary()
                            .not_null()
                            .default(Expr::cust("'[]'::jsonb")),
                    )
                    .col(ColumnDef::new(LabEntries::MemoryBudget).double().not_null().default(0.0))
                    .col(
                        ColumnDef::new(LabEntries::RequiredFeatures)
                            .json_binary()
                            .not_null()
                            .default(Expr::cust("'[]'::jsonb")),
                    )
                    .col(ColumnDef::new(LabEntries::Order).integer().not_null().default(0))
                    .col(ColumnDef::new(LabEntries::Visible).boolean().not_null().default(true))
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_lab_entries_order")
                    .table(LabEntries::Table)
                    .col(LabEntries::Order)
                    .to_owned(),
            )
            .await?;

        // ── hero_case_studies ────────────────────────────────────────────
        manager
            .create_table(
                Table::create()
                    .table(HeroCaseStudies::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(HeroCaseStudies::Id).uuid().not_null().primary_key())
                    .col(ColumnDef::new(HeroCaseStudies::Title).string().not_null())
                    .col(ColumnDef::new(HeroCaseStudies::Role).string().null())
                    .col(ColumnDef::new(HeroCaseStudies::TimeToShip).string().null())
                    .col(ColumnDef::new(HeroCaseStudies::Framework).string().null())
                    .col(ColumnDef::new(HeroCaseStudies::Problem).text().not_null())
                    .col(ColumnDef::new(HeroCaseStudies::ConstraintText).text().not_null())
                    .col(ColumnDef::new(HeroCaseStudies::Result).text().not_null())
                    .col(ColumnDef::new(HeroCaseStudies::Order).integer().not_null().default(0))
                    .col(ColumnDef::new(HeroCaseStudies::Visible).boolean().not_null().default(true))
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_hero_case_studies_order")
                    .table(HeroCaseStudies::Table)
                    .col(HeroCaseStudies::Order)
                    .to_owned(),
            )
            .await?;

        // ── blog_posts ───────────────────────────────────────────────────
        manager
            .create_table(
                Table::create()
                    .table(BlogPosts::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(BlogPosts::Id).uuid().not_null().primary_key())
                    .col(ColumnDef::new(BlogPosts::Title).string().not_null())
                    .col(ColumnDef::new(BlogPosts::Slug).string().not_null())
                    .col(ColumnDef::new(BlogPosts::Content).text().null())
                    .col(ColumnDef::new(BlogPosts::Excerpt).text().null())
                    .col(ColumnDef::new(BlogPosts::Tags).json_binary().null())
                    .col(ColumnDef::new(BlogPosts::PublishedAt).string().null())
                    .col(ColumnDef::new(BlogPosts::CoverImage).string().null())
                    .col(ColumnDef::new(BlogPosts::Visible).boolean().not_null().default(true))
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_blog_posts_slug")
                    .table(BlogPosts::Table)
                    .col(BlogPosts::Slug)
                    .unique()
                    .to_owned(),
            )
            .await?;

        // ── section_registry ─────────────────────────────────────────────
        manager
            .create_table(
                Table::create()
                    .table(SectionRegistry::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(SectionRegistry::Id)
                            .uuid()
                            .not_null()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(SectionRegistry::SectionId).string().not_null())
                    .col(ColumnDef::new(SectionRegistry::Label).string().not_null())
                    .col(ColumnDef::new(SectionRegistry::Route).string().not_null())
                    .col(
                        ColumnDef::new(SectionRegistry::Order)
                            .integer()
                            .not_null()
                            .default(0),
                    )
                    .col(
                        ColumnDef::new(SectionRegistry::Visible)
                            .boolean()
                            .not_null()
                            .default(true),
                    )
                    .col(
                        ColumnDef::new(SectionRegistry::AdminVisible)
                            .boolean()
                            .not_null()
                            .default(true),
                    )
                    .col(
                        ColumnDef::new(SectionRegistry::ViewMode)
                            .string()
                            .not_null()
                            .default("grid"),
                    )
                    .col(
                        ColumnDef::new(SectionRegistry::AnimationBg)
                            .string()
                            .not_null()
                            .default("none"),
                    )
                    .col(
                        ColumnDef::new(SectionRegistry::AnimationSpeed)
                            .double()
                            .not_null()
                            .default(1.0),
                    )
                    .col(
                        ColumnDef::new(SectionRegistry::AnimationOpacity)
                            .double()
                            .not_null()
                            .default(0.3),
                    )
                    .col(
                        ColumnDef::new(SectionRegistry::Immune)
                            .boolean()
                            .not_null()
                            .default(false),
                    )
                    .col(
                        ColumnDef::new(SectionRegistry::CellSpan)
                            .integer()
                            .not_null()
                            .default(1),
                    )
                    .col(
                        ColumnDef::new(SectionRegistry::CellAspect)
                            .string()
                            .not_null()
                            .default("1/1"),
                    )
                    .col(
                        ColumnDef::new(SectionRegistry::PreviewType)
                            .string()
                            .not_null()
                            .default("thumbnail"),
                    )
                    .col(ColumnDef::new(SectionRegistry::DataTable).string().null())
                    .col(
                        ColumnDef::new(SectionRegistry::AccentColor)
                            .string()
                            .not_null()
                            .default("#ffffff"),
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_section_registry_section_id")
                    .table(SectionRegistry::Table)
                    .col(SectionRegistry::SectionId)
                    .unique()
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_section_registry_order")
                    .table(SectionRegistry::Table)
                    .col(SectionRegistry::Order)
                    .to_owned(),
            )
            .await?;

        // ── pages ────────────────────────────────────────────────────────
        manager
            .create_table(
                Table::create()
                    .table(Pages::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(Pages::Id).uuid().not_null().primary_key())
                    .col(ColumnDef::new(Pages::PageId).string().not_null())
                    .col(ColumnDef::new(Pages::Label).string().not_null())
                    .col(ColumnDef::new(Pages::Route).string().not_null())
                    .col(ColumnDef::new(Pages::NavLabel).string().null())
                    .col(ColumnDef::new(Pages::NavOrder).integer().not_null().default(0))
                    .col(ColumnDef::new(Pages::NavVisible).boolean().not_null().default(true))
                    .col(ColumnDef::new(Pages::Visible).boolean().not_null().default(true))
                    .col(ColumnDef::new(Pages::Archived).boolean().null())
                    .col(
                        ColumnDef::new(Pages::Sections)
                            .json_binary()
                            .not_null()
                            .default(Expr::cust("'[]'::jsonb")),
                    )
                    .col(ColumnDef::new(Pages::ThemeOverrides).json_binary().null())
                    .col(ColumnDef::new(Pages::Meta).json_binary().null())
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_pages_page_id")
                    .table(Pages::Table)
                    .col(Pages::PageId)
                    .unique()
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_pages_nav_order")
                    .table(Pages::Table)
                    .col(Pages::NavOrder)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_pages_route")
                    .table(Pages::Table)
                    .col(Pages::Route)
                    .to_owned(),
            )
            .await?;

        // ── themes ───────────────────────────────────────────────────────
        manager
            .create_table(
                Table::create()
                    .table(Themes::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(Themes::Id).uuid().not_null().primary_key())
                    .col(ColumnDef::new(Themes::ThemeId).string().not_null())
                    .col(ColumnDef::new(Themes::Label).string().not_null())
                    .col(ColumnDef::new(Themes::ThemeType).string().not_null().default("dark"))
                    .col(
                        ColumnDef::new(Themes::Colors)
                            .json_binary()
                            .not_null()
                            .default(Expr::cust("'{}'::jsonb")),
                    )
                    .col(ColumnDef::new(Themes::Fonts).json_binary().null())
                    .col(ColumnDef::new(Themes::Spacing).json_binary().null())
                    .col(ColumnDef::new(Themes::Borders).json_binary().null())
                    .col(ColumnDef::new(Themes::IsBuiltIn).boolean().not_null().default(false))
                    .col(ColumnDef::new(Themes::IsDefault).boolean().not_null().default(false))
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_themes_theme_id")
                    .table(Themes::Table)
                    .col(Themes::ThemeId)
                    .unique()
                    .to_owned(),
            )
            .await?;

        // ── admin_history ────────────────────────────────────────────────
        manager
            .create_table(
                Table::create()
                    .table(AdminHistory::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(AdminHistory::Id).uuid().not_null().primary_key())
                    .col(ColumnDef::new(AdminHistory::TableName).string().not_null())
                    .col(ColumnDef::new(AdminHistory::Field).string().not_null())
                    .col(
                        ColumnDef::new(AdminHistory::OldValue)
                            .json_binary()
                            .not_null()
                            .default(Expr::cust("'null'::jsonb")),
                    )
                    .col(
                        ColumnDef::new(AdminHistory::NewValue)
                            .json_binary()
                            .not_null()
                            .default(Expr::cust("'null'::jsonb")),
                    )
                    .col(ColumnDef::new(AdminHistory::Timestamp).big_integer().not_null())
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_admin_history_table_field")
                    .table(AdminHistory::Table)
                    .col(AdminHistory::TableName)
                    .col(AdminHistory::Field)
                    .to_owned(),
            )
            .await?;

        // ── terminal_config ──────────────────────────────────────────────
        manager
            .create_table(
                Table::create()
                    .table(TerminalConfig::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(TerminalConfig::Id).uuid().not_null().primary_key())
                    .col(ColumnDef::new(TerminalConfig::Fortunes).json_binary().null())
                    .col(ColumnDef::new(TerminalConfig::AsciiLogo).text().null())
                    .col(ColumnDef::new(TerminalConfig::NeofetchFields).json_binary().null())
                    .col(ColumnDef::new(TerminalConfig::WhoamiOutput).text().null())
                    .col(ColumnDef::new(TerminalConfig::ProjectUrls).json_binary().null())
                    .col(ColumnDef::new(TerminalConfig::Skills).json_binary().null())
                    .col(ColumnDef::new(TerminalConfig::Packages).json_binary().null())
                    .col(ColumnDef::new(TerminalConfig::Visible).boolean().not_null().default(true))
                    .to_owned(),
            )
            .await?;

        // ── github_projects ──────────────────────────────────────────────
        manager
            .create_table(
                Table::create()
                    .table(GithubProjects::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(GithubProjects::Id).uuid().not_null().primary_key())
                    .col(ColumnDef::new(GithubProjects::RepoName).string().not_null())
                    .col(ColumnDef::new(GithubProjects::Description).text().not_null())
                    .col(ColumnDef::new(GithubProjects::Language).string().null())
                    .col(ColumnDef::new(GithubProjects::Url).string().not_null())
                    .col(ColumnDef::new(GithubProjects::Category).string().not_null())
                    .col(ColumnDef::new(GithubProjects::Enabled).boolean().not_null().default(true))
                    .col(ColumnDef::new(GithubProjects::Featured).boolean().not_null().default(false))
                    .col(ColumnDef::new(GithubProjects::Order).integer().not_null().default(0))
                    .col(ColumnDef::new(GithubProjects::LastSynced).big_integer().not_null().default(0))
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_github_projects_repo_name")
                    .table(GithubProjects::Table)
                    .col(GithubProjects::RepoName)
                    .unique()
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_github_projects_order")
                    .table(GithubProjects::Table)
                    .col(GithubProjects::Order)
                    .to_owned(),
            )
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Drop in reverse creation order. Indexes are dropped implicitly with
        // their tables on Postgres, so we don't drop them explicitly.
        manager
            .drop_table(Table::drop().table(GithubProjects::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(TerminalConfig::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(AdminHistory::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(Themes::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(Pages::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(SectionRegistry::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(BlogPosts::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(HeroCaseStudies::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(LabEntries::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(MinorEntries::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(GalleryItems::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(HeroConfig::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(DisplayConfig::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(ThumbnailConfig::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(GiftsConfig::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(OsConfig::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(ProcessConfig::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(LikesCategories::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(FeatureFlags::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(SiteConfig::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(TalksEntries::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(WorksEntries::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(AcademicEntries::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(CvSections::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(CvProfile::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(CvLanguages::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(CvEntries::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(Content::Table).to_owned())
            .await?;
        Ok(())
    }
}

// ── Table / column identifiers ────────────────────────────────────────────

#[derive(Iden)]
enum Content {
    Table,
    Id,
    Section,
    Title,
    Description,
    ContentBody,
    Media,
    Metadata,
    CreatedAt,
    UpdatedAt,
    Published,
    Order,
}

#[derive(Iden)]
enum CvEntries {
    Table,
    Id,
    EntryType,
    Title,
    Organization,
    Location,
    StartDate,
    EndDate,
    Description,
    Highlights,
    Tools,
    Collaborators,
    Url,
    Order,
    Visible,
}

#[derive(Iden)]
enum CvLanguages {
    Table,
    Id,
    Name,
    Level,
    Order,
    Visible,
}

#[derive(Iden)]
enum CvProfile {
    Table,
    Id,
    Name,
    JobTitle,
    Summary,
    Url,
    SameAs,
    KnowsAbout,
    Taglines,
    ShortBio,
    Location,
    Available,
    Email,
    Edition,
    CreatedDate,
}

#[derive(Iden)]
enum CvSections {
    Table,
    Id,
    Name,
    EntryType,
    Order,
    Visible,
}

#[derive(Iden)]
enum AcademicEntries {
    Table,
    Id,
    Title,
    Authors,
    Venue,
    Year,
    Description,
    ThumbnailUrl,
    PaperUrl,
    CodeUrl,
    DemoUrl,
    MuxPlaybackId,
    Order,
    Visible,
}

#[derive(Iden)]
enum WorksEntries {
    Table,
    Id,
    Title,
    Url,
    Category,
    Preview,
    PreviewMode,
    VideoPreview,
    Viewport,
    Cam,
    ObjectPosition,
    Description,
    Tools,
    Year,
    Month,
    Featured,
    MuxPlaybackId,
    FocalX,
    FocalY,
    Zoom,
    Order,
    Visible,
    StyleOverrides,
}

#[derive(Iden)]
enum TalksEntries {
    Table,
    Id,
    Title,
    EntryType,
    Year,
    Month,
    Description,
    Links,
    Featured,
    Category,
    Order,
    Visible,
}

#[derive(Iden)]
enum SiteConfig {
    Table,
    Id,
    Mode,
    SectionOrder,
    ParallaxSpeed,
    ReaderModeRoute,
    FooterEdition,
    FooterYear,
    NavMode,
    HeroVisual,
}

#[derive(Iden)]
enum FeatureFlags {
    Table,
    Id,
    Key,
    Enabled,
    Category,
}

#[derive(Iden)]
enum LikesCategories {
    Table,
    Id,
    Title,
    Items,
    Order,
    Visible,
}

#[derive(Iden)]
enum ProcessConfig {
    Table,
    Id,
    Phases,
    Visible,
}

#[derive(Iden)]
enum OsConfig {
    Table,
    Id,
    Icons,
    InitialWindows,
    DesktopColor,
    Visible,
}

#[derive(Iden)]
enum GiftsConfig {
    Table,
    Id,
    Title,
    Manifesto,
    CallToAction,
    ContactEmail,
    Visible,
}

#[derive(Iden)]
enum ThumbnailConfig {
    Table,
    Id,
    Section,
    DisplayMode,
    Columns,
    ShowPreview,
    PreviewOnHover,
    AspectRatio,
}

#[derive(Iden)]
enum DisplayConfig {
    Table,
    Id,
    Section,
    ViewMode,
    AnimationBg,
    AnimationSpeed,
    AnimationOpacity,
    Immune,
}

#[derive(Iden)]
enum HeroConfig {
    Table,
    Id,
    ShowVelocity,
    ShowAsciiDonut,
    ShowAsciiWave,
    ShowPixelArt,
    Layout,
    AccentColor,
    HeroNameSize,
    HeroNameWeight,
    HeroNameLetterSpacing,
    HeroNameLineHeight,
    HeroNameTextWrap,
}

#[derive(Iden)]
enum GalleryItems {
    Table,
    Id,
    Title,
    ThumbnailUrl,
    FullUrl,
    Category,
    Year,
    Description,
    MuxPlaybackId,
    Order,
    Visible,
}

#[derive(Iden)]
enum MinorEntries {
    Table,
    Id,
    Category,
    Text,
    Year,
    Note,
    Order,
    Visible,
}

#[derive(Iden)]
enum LabEntries {
    Table,
    Id,
    Title,
    Slug,
    Description,
    Status,
    Date,
    SourceUrl,
    EntryPoint,
    FallbackImage,
    Tags,
    MemoryBudget,
    RequiredFeatures,
    Order,
    Visible,
}

#[derive(Iden)]
enum HeroCaseStudies {
    Table,
    Id,
    Title,
    Role,
    TimeToShip,
    Framework,
    Problem,
    ConstraintText,
    Result,
    Order,
    Visible,
}

#[derive(Iden)]
enum BlogPosts {
    Table,
    Id,
    Title,
    Slug,
    Content,
    Excerpt,
    Tags,
    PublishedAt,
    CoverImage,
    Visible,
}

#[derive(Iden)]
enum SectionRegistry {
    Table,
    Id,
    SectionId,
    Label,
    Route,
    Order,
    Visible,
    AdminVisible,
    ViewMode,
    AnimationBg,
    AnimationSpeed,
    AnimationOpacity,
    Immune,
    CellSpan,
    CellAspect,
    PreviewType,
    DataTable,
    AccentColor,
}

#[derive(Iden)]
enum Pages {
    Table,
    Id,
    PageId,
    Label,
    Route,
    NavLabel,
    NavOrder,
    NavVisible,
    Visible,
    Archived,
    Sections,
    ThemeOverrides,
    Meta,
}

#[derive(Iden)]
enum Themes {
    Table,
    Id,
    ThemeId,
    Label,
    ThemeType,
    Colors,
    Fonts,
    Spacing,
    Borders,
    IsBuiltIn,
    IsDefault,
}

#[derive(Iden)]
enum AdminHistory {
    Table,
    Id,
    TableName,
    Field,
    OldValue,
    NewValue,
    Timestamp,
}

#[derive(Iden)]
enum TerminalConfig {
    Table,
    Id,
    Fortunes,
    AsciiLogo,
    NeofetchFields,
    WhoamiOutput,
    ProjectUrls,
    Skills,
    Packages,
    Visible,
}

#[derive(Iden)]
enum GithubProjects {
    Table,
    Id,
    RepoName,
    Description,
    Language,
    Url,
    Category,
    Enabled,
    Featured,
    Order,
    LastSynced,
}
