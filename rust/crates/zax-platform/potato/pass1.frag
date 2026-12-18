#version 300 es

precision highp float;
precision highp int;

struct UBO {
    mat4x4 MVP;
    vec4 SourceSize;
    vec4 OriginalSize;
    vec4 OriginalFeedbackSize;
    vec4 OutputSize;
    vec4 FinalViewportSize;
    vec4 DerezedPassSize;
    int FrameDirection;
    uint FrameCount;
    float HSM_RESOLUTION_DEBUG_ON;
    float HSM_SINDEN_BORDER_ON;
    float HSM_SINDEN_BORDER_OPACITY;
    float HSM_SINDEN_BORDER_BRIGHTNESS;
    float HSM_SINDEN_AMBIENT_LIGHTING;
    float HSM_SINDEN_BORDER_THICKNESS;
    float HSM_SINDEN_BORDER_EMPTY_TUBE_COMPENSATION;
    float HSM_CACHE_GRAPHICS_ON;
    float HSM_CACHE_UPDATE_INDICATOR_MODE;
    float HSM_GLOBAL_GRAPHICS_BRIGHTNESS;
    float HSM_STATIC_LAYERS_GAMMA;
    float HSM_AMBIENT_LIGHTING_OPACITY;
    float HSM_AMBIENT1_OPACITY;
    float HSM_AMBIENT2_OPACITY;
    float HSM_AMBIENT_LIGHTING_SWAP_IMAGE_MODE;
    float HSM_AMBIENT1_HUE;
    float HSM_AMBIENT1_SATURATION;
    float HSM_AMBIENT1_VALUE;
    float HSM_AMBIENT1_CONTRAST;
    float HSM_AMBIENT1_SCALE_KEEP_ASPECT;
    float HSM_AMBIENT1_SCALE_INHERIT_MODE;
    float HSM_AMBIENT1_SCALE;
    float HSM_AMBIENT1_SCALE_X;
    float HSM_AMBIENT1_ROTATE;
    float HSM_AMBIENT1_MIRROR_HORZ;
    float HSM_AMBIENT1_POS_INHERIT_MODE;
    float HSM_AMBIENT1_POSITION_X;
    float HSM_AMBIENT1_POSITION_Y;
    float HSM_AMBIENT1_DITHERING_SAMPLES;
    float HSM_AMBIENT2_HUE;
    float HSM_AMBIENT2_SATURATION;
    float HSM_AMBIENT2_VALUE;
    float HSM_AMBIENT2_CONTRAST;
    float HSM_AMBIENT2_SCALE_KEEP_ASPECT;
    float HSM_AMBIENT2_SCALE_INHERIT_MODE;
    float HSM_AMBIENT2_SCALE;
    float HSM_AMBIENT2_SCALE_X;
    float HSM_AMBIENT2_ROTATE;
    float HSM_AMBIENT2_MIRROR_HORZ;
    float HSM_AMBIENT2_POS_INHERIT_MODE;
    float HSM_AMBIENT2_POSITION_X;
    float HSM_AMBIENT2_POSITION_Y;
    float HSM_VIEWPORT_ZOOM;
    float HSM_VIEWPORT_POSITION_X;
    float HSM_VIEWPORT_POSITION_Y;
    float HSM_VIEWPORT_ZOOM_MASK;
    float HSM_FLIP_VIEWPORT_VERTICAL;
    float HSM_FLIP_VIEWPORT_HORIZONTAL;
    float HSM_FLIP_CORE_VERTICAL;
    float HSM_FLIP_CORE_HORIZONTAL;
    float HSM_ROTATE_CORE_IMAGE;
    float HSM_ASPECT_RATIO_ORIENTATION;
    float HSM_ASPECT_RATIO_MODE;
    float HSM_ASPECT_RATIO_EXPLICIT;
    float HSM_INT_SCALE_MODE;
    float HSM_INT_SCALE_MULTIPLE_OFFSET;
    float HSM_INT_SCALE_MULTIPLE_OFFSET_LONG;
    float HSM_INT_SCALE_MAX_HEIGHT;
    float HSM_VERTICAL_PRESET;
    float HSM_NON_INTEGER_SCALE;
    float HSM_USE_PHYSICAL_SIZE_FOR_NON_INTEGER;
    float HSM_PHYSICAL_MONITOR_ASPECT_RATIO;
    float HSM_PHYSICAL_MONITOR_DIAGONAL_SIZE;
    float HSM_PHYSICAL_SIM_TUBE_DIAGONAL_SIZE;
    float HSM_USE_IMAGE_FOR_PLACEMENT;
    float HSM_PLACEMENT_IMAGE_USE_HORIZONTAL;
    float HSM_PLACEMENT_IMAGE_MODE;
    float HSM_NON_INTEGER_SCALE_OFFSET;
    float HSM_USE_SNAP_TO_CLOSEST_INT_SCALE;
    float HSM_SNAP_TO_CLOSEST_INT_SCALE_TOLERANCE;
    float HSM_SCREEN_POSITION_X;
    float HSM_SCREEN_POSITION_Y;
    float HSM_CROP_MODE;
    float HSM_CROP_PERCENT_ZOOM;
    float HSM_CROP_PERCENT_TOP;
    float HSM_CROP_PERCENT_BOTTOM;
    float HSM_CROP_PERCENT_LEFT;
    float HSM_CROP_PERCENT_RIGHT;
    float HSM_CROP_BLACK_THRESHOLD;
    float HSM_SCANLINE_DIRECTION;
    float HSM_CORE_RES_SAMPLING_MULT_SCANLINE_DIR;
    float HSM_DOWNSAMPLE_BLUR_SCANLINE_DIR;
    float HSM_CORE_RES_SAMPLING_MULT_OPPOSITE_DIR;
    float HSM_DOWNSAMPLE_BLUR_OPPOSITE_DIR;
    float HSM_CORE_RES_SAMPLING_SHIFT_OPPOSITE_DIR;
    float HSM_INTERLACE_TRIGGER_RES;
    float HSM_INTERLACE_MODE;
    float HSM_INTERLACE_EFFECT_SMOOTHNESS_INTERS;
    float HSM_INTERLACE_SCANLINE_EFFECT;
    float iscans;
    float vga_mode;
    float hiscan;
    float HSM_FAKE_SCANLINE_MODE;
    float HSM_FAKE_SCANLINE_OPACITY;
    float HSM_FAKE_SCANLINE_RES_MODE;
    float HSM_FAKE_SCANLINE_RES;
    float HSM_FAKE_SCANLINE_INT_SCALE;
    float HSM_FAKE_SCANLINE_ROLL;
    float HSM_FAKE_SCANLINE_CURVATURE;
    float HSM_FAKE_SCANLINE_BRIGHTNESS_CUTOFF;
    float HSM_DUALSCREEN_MODE;
    float HSM_DUALSCREEN_CORE_IMAGE_SPLIT_MODE;
    float HSM_DUALSCREEN_CORE_IMAGE_SWAP_SCREENS;
    float HSM_DUALSCREEN_CORE_IMAGE_SPLIT_OFFSET;
    float HSM_DUALSCREEN_VIEWPORT_SPLIT_LOCATION;
    float HSM_DUALSCREEN_SHIFT_POSITION_WITH_SCALE;
    float HSM_DUALSCREEN_POSITION_OFFSET_BETWEEN_SCREENS;
    float HSM_2ND_SCREEN_ASPECT_RATIO_MODE;
    float HSM_2ND_SCREEN_INDEPENDENT_SCALE;
    float HSM_2ND_SCREEN_SCALE_OFFSET;
    float HSM_2ND_SCREEN_POS_X;
    float HSM_2ND_SCREEN_POS_Y;
    float HSM_2ND_SCREEN_CROP_PERCENT_ZOOM;
    float HSM_2ND_SCREEN_CROP_PERCENT_TOP;
    float HSM_2ND_SCREEN_CROP_PERCENT_BOTTOM;
    float HSM_2ND_SCREEN_CROP_PERCENT_LEFT;
    float HSM_2ND_SCREEN_CROP_PERCENT_RIGHT;
    float HSM_CURVATURE_MODE;
    float HSM_CURVATURE_2D_SCALE_LONG_AXIS;
    float HSM_CURVATURE_2D_SCALE_SHORT_AXIS;
    float HSM_CURVATURE_3D_RADIUS;
    float HSM_CURVATURE_3D_VIEW_DIST;
    float HSM_CURVATURE_3D_TILT_ANGLE_X;
    float HSM_CURVATURE_3D_TILT_ANGLE_Y;
    float HSM_CRT_CURVATURE_SCALE;
    float HSM_SIGNAL_NOISE_ON;
    float HSM_SIGNAL_NOISE_AMOUNT;
    float HSM_SIGNAL_NOISE_BLACK_LEVEL;
    float HSM_SIGNAL_NOISE_SIZE_MODE;
    float HSM_SIGNAL_NOISE_SIZE_MULT;
    float HSM_SIGNAL_NOISE_TYPE;
    float HSM_ANTI_FLICKER_ON;
    float HSM_ANTI_FLICKER_THRESHOLD;
    float HSM_AB_COMPARE_SHOW_MODE;
    float HSM_AB_COMPARE_AREA;
    float HSM_AB_COMPARE_FREEZE_CRT_TUBE;
    float HSM_AB_COMPARE_FREEZE_GRAPHICS;
    float HSM_AB_COMPARE_SPLIT_AREA;
    float HSM_AB_COMPARE_SPLIT_POSITION;
    float HSM_SHOW_PASS_INDEX;
    float HSM_SHOW_PASS_ALPHA;
    float HSM_SHOW_PASS_APPLY_SCREEN_COORD;
    float HSM_SCREEN_VIGNETTE_ON;
    float HSM_SCREEN_VIGNETTE_DUALSCREEN_VIS_MODE;
    float HSM_SCREEN_VIGNETTE_STRENGTH;
    float HSM_SCREEN_VIGNETTE_POWER;
    float HSM_SCREEN_VIGNETTE_IN_REFLECTION;
    float HSM_MONOCHROME_MODE;
    float HSM_MONOCHROME_BRIGHTNESS;
    float HSM_MONOCHROME_GAMMA;
    float HSM_MONOCHROME_HUE_OFFSET;
    float HSM_MONOCHROME_SATURATION;
    float HSM_MONOCHROME_DUALSCREEN_VIS_MODE;
    float HSM_SCREEN_REFLECTION_SCALE;
    float HSM_SCREEN_REFLECTION_POS_X;
    float HSM_SCREEN_REFLECTION_POS_Y;
    float HSM_TUBE_DIFFUSE_MODE;
    float HSM_TUBE_DIFFUSE_IMAGE_DUALSCREEN_VIS_MODE;
    float HSM_TUBE_OPACITY;
    float HSM_TUBE_DIFFUSE_IMAGE_AMOUNT;
    float HSM_TUBE_DIFFUSE_IMAGE_HUE;
    float HSM_TUBE_DIFFUSE_IMAGE_COLORIZE_ON;
    float HSM_TUBE_DIFFUSE_IMAGE_SATURATION;
    float HSM_TUBE_DIFFUSE_IMAGE_BRIGHTNESS;
    float HSM_TUBE_DIFFUSE_IMAGE_GAMMA;
    float HSM_TUBE_DIFFUSE_IMAGE_AMBIENT_LIGHTING;
    float HSM_TUBE_DIFFUSE_IMAGE_AMBIENT2_LIGHTING;
    float HSM_TUBE_DIFFUSE_IMAGE_SCALE;
    float HSM_TUBE_DIFFUSE_IMAGE_SCALE_X;
    float HSM_TUBE_DIFFUSE_IMAGE_ROTATION;
    float HSM_TUBE_EMPTY_THICKNESS;
    float HSM_TUBE_EMPTY_THICKNESS_X_SCALE;
    float HSM_TUBE_DIFFUSE_FORCE_ASPECT;
    float HSM_TUBE_EXPLICIT_ASPECT;
    float HSM_SCREEN_CORNER_RADIUS_SCALE;
    float HSM_TUBE_COLORED_GEL_IMAGE_ON;
    float HSM_TUBE_COLORED_GEL_IMAGE_DUALSCREEN_VIS_MODE;
    float HSM_TUBE_COLORED_GEL_IMAGE_MULTIPLY_AMOUNT;
    float HSM_TUBE_COLORED_GEL_IMAGE_NORMAL_AMOUNT;
    float HSM_TUBE_COLORED_GEL_IMAGE_NORMAL_BRIGHTNESS;
    float HSM_TUBE_COLORED_GEL_IMAGE_NORMAL_VIGNETTE;
    float HSM_TUBE_COLORED_GEL_IMAGE_TRANSPARENCY_THRESHOLD;
    float HSM_TUBE_COLORED_GEL_IMAGE_ADDITIVE_AMOUNT;
    float HSM_SHOW_CRT_ON_TOP_OF_COLORED_GEL;
    float HSM_TUBE_SHADOW_IMAGE_ON;
    float HSM_TUBE_SHADOW_IMAGE_OPACITY;
    float HSM_TUBE_SHADOW_IMAGE_SCALE_X;
    float HSM_TUBE_SHADOW_IMAGE_SCALE_Y;
    float HSM_TUBE_SHADOW_IMAGE_POS_X;
    float HSM_TUBE_SHADOW_IMAGE_POS_Y;
    float HSM_TUBE_SHADOW_CURVATURE_SCALE;
    float HSM_TUBE_COLORED_GEL_IMAGE_AMBIENT_LIGHTING;
    float HSM_TUBE_COLORED_GEL_IMAGE_AMBIENT2_LIGHTING;
    float HSM_TUBE_COLORED_GEL_IMAGE_FAKE_SCANLINE_AMOUNT;
    float HSM_TUBE_COLORED_GEL_IMAGE_SCALE;
    float HSM_TUBE_COLORED_GEL_IMAGE_FLIP_HORIZONTAL;
    float HSM_TUBE_COLORED_GEL_IMAGE_FLIP_VERTICAL;
    float HSM_TUBE_STATIC_REFLECTION_IMAGE_ON;
    float HSM_TUBE_STATIC_REFLECTION_IMAGE_DUALSCREEN_VIS_MODE;
    float HSM_TUBE_STATIC_REFLECTION_IMAGE_OPACITY;
    float HSM_TUBE_STATIC_OPACITY_DIFFUSE_MULTIPLY;
    float HSM_TUBE_STATIC_BLACK_LEVEL;
    float HSM_TUBE_STATIC_AMBIENT_LIGHTING;
    float HSM_TUBE_STATIC_AMBIENT2_LIGHTING;
    float HSM_TUBE_STATIC_SCALE;
    float HSM_TUBE_STATIC_SCALE_X;
    float HSM_TUBE_STATIC_POS_X;
    float HSM_TUBE_STATIC_POS_Y;
    float HSM_TUBE_STATIC_SHADOW_OPACITY;
    float HSM_TUBE_STATIC_DITHER_SAMPLES;
    float HSM_TUBE_STATIC_DITHER_DISTANCE;
    float HSM_TUBE_STATIC_DITHER_AMOUNT;
    float HSM_CRT_BLEND_MODE;
    float HSM_CRT_BLEND_AMOUNT;
    float HSM_CRT_SCREEN_BLEND_MODE;
    float HSM_GLOBAL_CORNER_RADIUS;
    float HSM_TUBE_BLACK_EDGE_CORNER_RADIUS_SCALE;
    float HSM_TUBE_BLACK_EDGE_SHARPNESS;
    float HSM_TUBE_BLACK_EDGE_CURVATURE_SCALE;
    float HSM_TUBE_BLACK_EDGE_THICKNESS;
    float HSM_TUBE_BLACK_EDGE_THICKNESS_X_SCALE;
    float HSM_BZL_USE_INDEPENDENT_SCALE;
    float HSM_BZL_INDEPENDENT_SCALE;
    float HSM_BZL_USE_INDEPENDENT_CURVATURE;
    float HSM_BZL_INDEPENDENT_CURVATURE_SCALE_LONG_AXIS;
    float HSM_BZL_INDEPENDENT_CURVATURE_SCALE_SHORT_AXIS;
    float HSM_BZL_OPACITY;
    float HSM_BZL_BLEND_MODE;
    float HSM_BZL_WIDTH;
    float HSM_BZL_HEIGHT;
    float HSM_BZL_SCALE_OFFSET;
    float HSM_BZL_INNER_CURVATURE_SCALE;
    float HSM_BZL_INNER_CORNER_RADIUS_SCALE;
    float HSM_BZL_OUTER_CURVATURE_SCALE;
    float HSM_BZL_INNER_EDGE_THICKNESS;
    float HSM_BZL_INNER_EDGE_SHARPNESS;
    float HSM_BZL_OUTER_CORNER_RADIUS_SCALE;
    float HSM_BZL_INNER_EDGE_SHADOW;
    float HSM_BZL_COLOR_HUE;
    float HSM_BZL_COLOR_SATURATION;
    float HSM_BZL_COLOR_VALUE;
    float HSM_BZL_NOISE;
    float HSM_BZL_BRIGHTNESS;
    float HSM_BZL_BRIGHTNESS_MULT_TOP;
    float HSM_BZL_BRIGHTNESS_MULT_BOTTOM;
    float HSM_BZL_BRIGHTNESS_MULT_SIDES;
    float HSM_BZL_BRIGHTNESS_MULT_SIDE_LEFT;
    float HSM_BZL_BRIGHTNESS_MULT_SIDE_RIGHT;
    float HSM_BZL_HIGHLIGHT;
    float HSM_BZL_INNER_EDGE_HIGHLIGHT;
    float HSM_BZL_AMBIENT_LIGHTING_MULTIPLIER;
    float HSM_BZL_AMBIENT2_LIGHTING_MULTIPLIER;
    float HSM_FRM_USE_INDEPENDENT_COLOR;
    float HSM_FRM_COLOR_HUE;
    float HSM_FRM_COLOR_SATURATION;
    float HSM_FRM_COLOR_VALUE;
    float HSM_FRM_NOISE;
    float HSM_FRM_OUTER_CURVATURE_SCALE;
    float HSM_FRM_THICKNESS;
    float HSM_FRM_THICKNESS_SCALE_X;
    float HSM_FRM_OUTER_POS_Y;
    float HSM_FRM_INNER_EDGE_THICKNESS;
    float HSM_FRM_INNER_EDGE_HIGHLIGHT;
    float HSM_FRM_OUTER_EDGE_THICKNESS;
    float HSM_FRM_OUTER_EDGE_SHADING;
    float HSM_FRM_OUTER_CORNER_RADIUS;
    float HSM_BZL_OUTER_POSITION_Y;
    float HSM_FRM_SHADOW_OPACITY;
    float HSM_FRM_SHADOW_WIDTH;
    float HSM_REFLECT_CORNER_FADE;
    float HSM_REFLECT_CORNER_INNER_SPREAD;
    float HSM_REFLECT_CORNER_OUTER_SPREAD;
    float HSM_REFLECT_CORNER_ROTATION_OFFSET_TOP;
    float HSM_REFLECT_CORNER_ROTATION_OFFSET_BOTTOM;
    float HSM_REFLECT_CORNER_SPREAD_FALLOFF;
    float HSM_REFLECT_CORNER_FADE_DISTANCE;
    float HSM_REFLECT_GLOBAL_AMOUNT;
    float HSM_REFLECT_GLOBAL_GAMMA_ADJUST;
    float HSM_REFLECT_BEZEL_INNER_EDGE_AMOUNT;
    float HSM_REFLECT_BEZEL_INNER_EDGE_FULLSCREEN_GLOW;
    float HSM_REFLECT_FRAME_INNER_EDGE_AMOUNT;
    float HSM_REFLECT_FRAME_INNER_EDGE_SHARPNESS;
    float HSM_REFLECT_SHOW_TUBE_FX_AMOUNT;
    float HSM_REFLECT_DIRECT_AMOUNT;
    float HSM_REFLECT_DIFFUSED_AMOUNT;
    float HSM_REFLECT_FULLSCREEN_GLOW;
    float HSM_REFLECT_FULLSCREEN_GLOW_GAMMA;
    float HSM_REFLECT_FADE_AMOUNT;
    float HSM_REFLECT_RADIAL_FADE_WIDTH;
    float HSM_REFLECT_RADIAL_FADE_HEIGHT;
    float HSM_REFLECT_LATERAL_OUTER_FADE_POSITION;
    float HSM_REFLECT_LATERAL_OUTER_FADE_DISTANCE;
    float HSM_REFLECT_NOISE_AMOUNT;
    float HSM_REFLECT_NOISE_SAMPLES;
    float HSM_REFLECT_NOISE_SAMPLE_DISTANCE;
    float HSM_REFLECT_BLUR_NUM_SAMPLES;
    float HSM_REFLECT_BLUR_FALLOFF_DISTANCE;
    float HSM_REFLECT_BLUR_MIN;
    float HSM_REFLECT_BLUR_MAX;
    float HSM_REFLECT_MASK_IMAGE_AMOUNT;
    float HSM_REFLECT_MASK_FOLLOW_LAYER;
    float HSM_REFLECT_MASK_FOLLOW_MODE;
    float HSM_REFLECT_MASK_BRIGHTNESS;
    float HSM_REFLECT_MASK_BLACK_LEVEL;
    float HSM_REFLECT_MASK_MIPMAPPING_BLEND_BIAS;
    float HSM_GLASS_BORDER_ON;
    float HSM_REFLECT_VIGNETTE_AMOUNT;
    float HSM_REFLECT_VIGNETTE_SIZE;
    float HSM_POTATO_SHOW_BG_OVER_SCREEN;
    float HSM_POTATO_COLORIZE_CRT_WITH_BG;
    float HSM_POTATO_COLORIZE_BRIGHTNESS;
    float HSM_STANDARD_DECAL_SCALE_WITH_FRAME;
    float HSM_STANDARD_TOP_SCALE_WITH_FRAME;
    float HSM_BG_LAYER_ORDER;
    float HSM_VIEWPORT_VIGNETTE_LAYER_ORDER;
    float HSM_CRT_LAYER_ORDER;
    float HSM_DEVICE_LAYER_ORDER;
    float HSM_DEVICELED_LAYER_ORDER;
    float HSM_CAB_GLASS_LAYER_ORDER;
    float HSM_DECAL_LAYER_ORDER;
    float HSM_LED_LAYER_ORDER;
    float HSM_TOP_LAYER_ORDER;
    float HSM_CUTOUT_ASPECT_MODE;
    float HSM_CUTOUT_EXPLICIT_ASPECT;
    float HSM_CUTOUT_FOLLOW_LAYER;
    float HSM_CUTOUT_FOLLOW_FULL_USES_ZOOM;
    float HSM_CUTOUT_SCALE;
    float HSM_CUTOUT_SCALE_X;
    float HSM_CUTOUT_CORNER_RADIUS;
    float HSM_CUTOUT_POS_X;
    float HSM_CUTOUT_POS_Y;
    float HSM_BG_OPACITY;
    float HSM_BG_HUE;
    float HSM_BG_COLORIZE_ON;
    float HSM_BG_SATURATION;
    float HSM_BG_BRIGHTNESS;
    float HSM_BG_GAMMA;
    float HSM_BG_AMBIENT_LIGHTING_MULTIPLIER;
    float HSM_BG_AMBIENT2_LIGHTING_MULTIPLIER;
    float HSM_BG_APPLY_AMBIENT_IN_ADD_MODE;
    float HSM_BG_BLEND_MODE;
    float HSM_BG_SOURCE_MATTE_TYPE;
    float HSM_BG_MASK_MODE;
    float HSM_BG_CUTOUT_MODE;
    float HSM_BG_DUALSCREEN_VIS_MODE;
    float HSM_BG_FOLLOW_LAYER;
    float HSM_BG_FOLLOW_MODE;
    float HSM_BG_FOLLOW_FULL_USES_ZOOM;
    float HSM_BG_FILL_MODE;
    float HSM_BG_SPLIT_PRESERVE_CENTER;
    float HSM_BG_SPLIT_REPEAT_WIDTH;
    float HSM_BG_SCALE;
    float HSM_BG_SCALE_X;
    float HSM_BG_POS_X;
    float HSM_BG_POS_Y;
    float HSM_BG_WRAP_MODE;
    float HSM_BG_MIPMAPPING_BLEND_BIAS;
    float HSM_VIEWPORT_VIGNETTE_OPACITY;
    float HSM_VIEWPORT_VIGNETTE_MASK_MODE;
    float HSM_VIEWPORT_VIGNETTE_CUTOUT_MODE;
    float HSM_VIEWPORT_VIGNETTE_FOLLOW_LAYER;
    float HSM_VIEWPORT_VIGNETTE_SCALE;
    float HSM_VIEWPORT_VIGNETTE_SCALE_X;
    float HSM_VIEWPORT_VIGNETTE_POS_X;
    float HSM_VIEWPORT_VIGNETTE_POS_Y;
    float HSM_LED_OPACITY;
    float HSM_LED_HUE;
    float HSM_LED_COLORIZE_ON;
    float HSM_LED_SATURATION;
    float HSM_LED_BRIGHTNESS;
    float HSM_LED_GAMMA;
    float HSM_LED_AMBIENT_LIGHTING_MULTIPLIER;
    float HSM_LED_AMBIENT2_LIGHTING_MULTIPLIER;
    float HSM_LED_APPLY_AMBIENT_IN_ADD_MODE;
    float HSM_LED_BLEND_MODE;
    float HSM_LED_SOURCE_MATTE_TYPE;
    float HSM_LED_MASK_MODE;
    float HSM_LED_CUTOUT_MODE;
    float HSM_LED_DUALSCREEN_VIS_MODE;
    float HSM_LED_FOLLOW_LAYER;
    float HSM_LED_FOLLOW_MODE;
    float HSM_LED_FOLLOW_FULL_USES_ZOOM;
    float HSM_LED_FILL_MODE;
    float HSM_LED_SPLIT_PRESERVE_CENTER;
    float HSM_LED_SPLIT_REPEAT_WIDTH;
    float HSM_LED_SCALE;
    float HSM_LED_SCALE_X;
    float HSM_LED_POS_X;
    float HSM_LED_POS_Y;
    float HSM_LED_MIPMAPPING_BLEND_BIAS;
    float HSM_DEVICE_OPACITY;
    float HSM_DEVICE_HUE;
    float HSM_DEVICE_COLORIZE_ON;
    float HSM_DEVICE_SATURATION;
    float HSM_DEVICE_BRIGHTNESS;
    float HSM_DEVICE_GAMMA;
    float HSM_DEVICE_AMBIENT_LIGHTING_MULTIPLIER;
    float HSM_DEVICE_AMBIENT2_LIGHTING_MULTIPLIER;
    float HSM_DEVICE_APPLY_AMBIENT_IN_ADD_MODE;
    float HSM_DEVICE_BLEND_MODE;
    float HSM_DEVICE_SOURCE_MATTE_TYPE;
    float HSM_DEVICE_MASK_MODE;
    float HSM_DEVICE_CUTOUT_MODE;
    float HSM_DEVICE_DUALSCREEN_VIS_MODE;
    float HSM_DEVICE_FOLLOW_LAYER;
    float HSM_DEVICE_FOLLOW_MODE;
    float HSM_DEVICE_FOLLOW_FULL_USES_ZOOM;
    float HSM_DEVICE_FILL_MODE;
    float HSM_DEVICE_SPLIT_PRESERVE_CENTER;
    float HSM_DEVICE_SPLIT_REPEAT_WIDTH;
    float HSM_DEVICE_SCALE;
    float HSM_DEVICE_SCALE_X;
    float HSM_DEVICE_POS_X;
    float HSM_DEVICE_POS_Y;
    float HSM_DEVICE_MIPMAPPING_BLEND_BIAS;
    float HSM_DEVICELED_OPACITY;
    float HSM_DEVICELED_HUE;
    float HSM_DEVICELED_COLORIZE_ON;
    float HSM_DEVICELED_SATURATION;
    float HSM_DEVICELED_BRIGHTNESS;
    float HSM_DEVICELED_GAMMA;
    float HSM_DEVICELED_AMBIENT_LIGHTING_MULTIPLIER;
    float HSM_DEVICELED_AMBIENT2_LIGHTING_MULTIPLIER;
    float HSM_DEVICELED_APPLY_AMBIENT_IN_ADD_MODE;
    float HSM_DEVICELED_BLEND_MODE;
    float HSM_DEVICELED_SOURCE_MATTE_TYPE;
    float HSM_DEVICELED_MASK_MODE;
    float HSM_DEVICELED_CUTOUT_MODE;
    float HSM_DEVICELED_DUALSCREEN_VIS_MODE;
    float HSM_DEVICELED_FOLLOW_LAYER;
    float HSM_DEVICELED_FOLLOW_MODE;
    float HSM_DEVICELED_FOLLOW_FULL_USES_ZOOM;
    float HSM_DEVICELED_FILL_MODE;
    float HSM_DEVICELED_SPLIT_PRESERVE_CENTER;
    float HSM_DEVICELED_SPLIT_REPEAT_WIDTH;
    float HSM_DEVICELED_SCALE;
    float HSM_DEVICELED_SCALE_X;
    float HSM_DEVICELED_POS_X;
    float HSM_DEVICELED_POS_Y;
    float HSM_DEVICELED_MIPMAPPING_BLEND_BIAS;
    float HSM_FRM_OPACITY;
    float HSM_FRM_BLEND_MODE;
    float HSM_FRM_TEXTURE_OPACITY;
    float HSM_FRM_TEXTURE_BLEND_MODE;
    float HSM_DECAL_OPACITY;
    float HSM_DECAL_HUE;
    float HSM_DECAL_COLORIZE_ON;
    float HSM_DECAL_SATURATION;
    float HSM_DECAL_BRIGHTNESS;
    float HSM_DECAL_GAMMA;
    float HSM_DECAL_AMBIENT_LIGHTING_MULTIPLIER;
    float HSM_DECAL_AMBIENT2_LIGHTING_MULTIPLIER;
    float HSM_DECAL_APPLY_AMBIENT_IN_ADD_MODE;
    float HSM_DECAL_BLEND_MODE;
    float HSM_DECAL_SOURCE_MATTE_TYPE;
    float HSM_DECAL_MASK_MODE;
    float HSM_DECAL_CUTOUT_MODE;
    float HSM_DECAL_DUALSCREEN_VIS_MODE;
    float HSM_DECAL_FOLLOW_LAYER;
    float HSM_DECAL_FOLLOW_MODE;
    float HSM_DECAL_FOLLOW_FULL_USES_ZOOM;
    float HSM_DECAL_FILL_MODE;
    float HSM_DECAL_SPLIT_PRESERVE_CENTER;
    float HSM_DECAL_SPLIT_REPEAT_WIDTH;
    float HSM_DECAL_SCALE;
    float HSM_DECAL_SCALE_X;
    float HSM_DECAL_POS_X;
    float HSM_DECAL_POS_Y;
    float HSM_DECAL_MIPMAPPING_BLEND_BIAS;
    float HSM_CAB_GLASS_OPACITY;
    float HSM_CAB_GLASS_HUE;
    float HSM_CAB_GLASS_COLORIZE_ON;
    float HSM_CAB_GLASS_SATURATION;
    float HSM_CAB_GLASS_BRIGHTNESS;
    float HSM_CAB_GLASS_GAMMA;
    float HSM_CAB_GLASS_AMBIENT_LIGHTING_MULTIPLIER;
    float HSM_CAB_GLASS_AMBIENT2_LIGHTING_MULTIPLIER;
    float HSM_CAB_GLASS_APPLY_AMBIENT_IN_ADD_MODE;
    float HSM_CAB_GLASS_BLEND_MODE;
    float HSM_CAB_GLASS_SOURCE_MATTE_TYPE;
    float HSM_CAB_GLASS_MASK_MODE;
    float HSM_CAB_GLASS_CUTOUT_MODE;
    float HSM_CAB_GLASS_DUALSCREEN_VIS_MODE;
    float HSM_CAB_GLASS_FOLLOW_LAYER;
    float HSM_CAB_GLASS_FOLLOW_MODE;
    float HSM_CAB_GLASS_FOLLOW_FULL_USES_ZOOM;
    float HSM_CAB_GLASS_FILL_MODE;
    float HSM_CAB_GLASS_SPLIT_PRESERVE_CENTER;
    float HSM_CAB_GLASS_SPLIT_REPEAT_WIDTH;
    float HSM_CAB_GLASS_SCALE;
    float HSM_CAB_GLASS_SCALE_X;
    float HSM_CAB_GLASS_POS_X;
    float HSM_CAB_GLASS_POS_Y;
    float HSM_CAB_GLASS_MIPMAPPING_BLEND_BIAS;
    float HSM_TOP_OPACITY;
    float HSM_TOP_HUE;
    float HSM_TOP_COLORIZE_ON;
    float HSM_TOP_SATURATION;
    float HSM_TOP_BRIGHTNESS;
    float HSM_TOP_GAMMA;
    float HSM_TOP_AMBIENT_LIGHTING_MULTIPLIER;
    float HSM_TOP_AMBIENT2_LIGHTING_MULTIPLIER;
    float HSM_TOP_APPLY_AMBIENT_IN_ADD_MODE;
    float HSM_TOP_BLEND_MODE;
    float HSM_TOP_SOURCE_MATTE_TYPE;
    float HSM_TOP_MASK_MODE;
    float HSM_TOP_CUTOUT_MODE;
    float HSM_TOP_DUALSCREEN_VIS_MODE;
    float HSM_TOP_FOLLOW_LAYER;
    float HSM_TOP_FOLLOW_MODE;
    float HSM_TOP_FOLLOW_FULL_USES_ZOOM;
    float HSM_TOP_FILL_MODE;
    float HSM_TOP_SPLIT_PRESERVE_CENTER;
    float HSM_TOP_SPLIT_REPEAT_WIDTH;
    float HSM_TOP_SCALE;
    float HSM_TOP_SCALE_X;
    float HSM_TOP_POS_X;
    float HSM_TOP_POS_Y;
    float HSM_TOP_MIRROR_WRAP;
    float HSM_TOP_MIPMAPPING_BLEND_BIAS;
    float HSM_RENDER_SIMPLE_MODE;
    float HSM_RENDER_SIMPLE_MASK_TYPE;
    float HSM_LAYERING_DEBUG_MASK_MODE;
    float HSM_INTRO_LOGO_BLEND_MODE;
    float HSM_INTRO_LOGO_FLIP_VERTICAL;
    float HSM_INTRO_NOISE_BLEND_MODE;
    float HSM_INTRO_NOISE_HOLD;
    float HSM_INTRO_NOISE_FADE_OUT;
    float HSM_INTRO_SOLID_BLACK_HOLD;
    float HSM_INTRO_SOLID_BLACK_FADE_OUT;
    float HSM_INTRO_SOLID_COLOR_BLEND_MODE;
    float HSM_INTRO_LOGO_OVER_SOLID_COLOR;
    float HSM_INTRO_LOGO_PLACEMENT;
    float HSM_INTRO_LOGO_HEIGHT;
    float HSM_INTRO_LOGO_POS_X;
    float HSM_INTRO_LOGO_POS_Y;
    float HSM_INTRO_WHEN_TO_SHOW;
    float HSM_INTRO_SPEED;
    float HSM_INTRO_LOGO_WAIT;
    float HSM_INTRO_LOGO_FADE_IN;
    float HSM_INTRO_LOGO_HOLD;
    float HSM_INTRO_LOGO_FADE_OUT;
    float HSM_INTRO_SOLID_COLOR_HUE;
    float HSM_INTRO_SOLID_COLOR_SAT;
    float HSM_INTRO_SOLID_COLOR_VALUE;
    float HSM_INTRO_SOLID_COLOR_HOLD;
    float HSM_INTRO_SOLID_COLOR_FADE_OUT;
    float GAMMA_INPUT;
    float gamma_out;
    float post_br;
    float post_br_affect_black_level;
    float m_glow;
    float m_glow_low;
    float m_glow_high;
    float m_glow_dist;
    float m_glow_mask;
    float smask_mit;
    float bmask;
    float bmask1_;
    float hmask1_;
    float glow;
    float bloom;
    float mask_bloom;
    float bloom_dist;
    float halation;
    float TATE;
    float IOS;
    float HSM_OVERSCAN_RASTER_BLOOM_ON;
    float HSM_OVERSCAN_RASTER_BLOOM_MODE;
    float HSM_OVERSCAN_RASTER_BLOOM_AMOUNT;
    float HSM_OVERSCAN_RASTER_BLOOM_NEUTRAL_RANGE;
    float HSM_OVERSCAN_RASTER_BLOOM_NEUTRAL_RANGE_CENTER;
    float HSM_OVERSCAN_AMOUNT;
    float HSM_OVERSCAN_X;
    float HSM_OVERSCAN_Y;
    float prescalex;
    float c_shape;
    float sborder;
    float csize;
    float bsize1_;
    float warpX;
    float warpY;
    float gamma_c;
    float brightboost;
    float brightboost1_;
    float clips;
    float blendMode;
    float gsl;
    float scanline1_;
    float scanline2_;
    float beam_min;
    float beam_max;
    float tds;
    float beam_size;
    float vertmask;
    float scans;
    float scan_falloff;
    float spike;
    float ssharp;
    float ring;
    float no_scanlines;
    float scangamma;
    float rolling_scan;
    float h_sharp;
    float s_sharp;
    float smart_ei;
    float ei_limit;
    float sth;
    float barspeed;
    float barintensity;
    float bardir;
    float shadowMask;
    float maskstr;
    float mcut;
    float maskboost;
    float masksize;
    float mask_zoom;
    float mzoom_sh;
    float masksizeautothreshold;
    float maskDark;
    float maskLight;
    float mask_gamma;
    float slotmask;
    float slotmask1_;
    float slotwidth;
    float double_slot;
    float slotms;
    float smoothmask;
    float mshift;
    float mask_layout;
    float GDV_DECONVERGENCE_ON;
    float decons;
    float deconrr;
    float deconrg;
    float deconrb;
    float deconrry;
    float deconrgy;
    float deconrby;
    float deconsmooth;
    float dctypex;
    float dctypey;
    float dcscalemode;
    float GDV_NOISE_ON;
    float addnoised;
    float noisetype;
    float noiseresd;
    float noiseresd4kmult;
    float g_grade_on;
    float g_Dark_to_Dim;
    float g_GCompress;
    float wp_temperature;
    float g_analog;
    float g_digital;
    float g_sfixes;
    float g_MD_Pal;
    float g_SMS_bl;
    float g_CRT_br;
    float g_CRT_bg;
    float g_CRT_bb;
    float g_CRT_rf;
    float g_CRT_sl;
    float g_satr;
    float g_satg;
    float g_satb;
    float AS;
    float asat;
    float hcrt_h_size;
    float hcrt_v_size;
    float hcrt_h_cent;
    float hcrt_v_cent;
    float hcrt_pin_phase;
    float hcrt_pin_amp;
};
float FOLLOW_MODE_SCALE_AND_POS = 0.0;

float FOLLOW_MODE_EXACT = 0.0;

float NEGATIVE_CROP_EXPAND_MULTIPLIER = 0.0;

float MAX_NEGATIVE_CROP = 0.0;

float DEFAULT_SCREEN_ASPECT = 0.0;

float DEFAULT_BEZEL_ASPECT = 0.0;

vec2 DEFAULT_SCREEN_SCALE = vec2(0.0);

vec2 DEFAULT_BEZEL_SCALE = vec2(0.0);

int INFOCACHE_MAX_INDEX = 0;

bool CACHE_INFO_CHANGED = false;

float CURRENT_FRAME_FROM_CACHE_INFO = 0.0;

float TUBE_DIFFUSE_MASK = 0.0;

float TUBE_MASK = 0.0;

float BEZEL_MASK = 0.0;

float INSIDE_BEZEL_MASK = 0.0;

float OUTSIDE_TUBE_MASK_FOR_IMAGE = 0.0;

float FRAME_MASK = 0.0;

float FRAME_MASK_FOR_IMAGE = 0.0;

float OUTSIDE_BEZEL_MASK = 0.0;

float OUTSIDE_FRAME_MASK_FOR_IMAGE = 0.0;

float OUTSIDE_FRAME_MASK = 0.0;

float CUTOUT_MASK = 0.0;

float SCREEN_INDEX = 0.0;

float SCREEN_ASPECT = 0.0;

vec2 SCREEN_SCALE = vec2(0.0);

vec2 SCREEN_SCALE_WITH_ZOOM = vec2(0.0);

vec2 SCREEN_POS_OFFSET = vec2(0.0);

vec2 SCREEN_SCALE_2ND_SCREEN = vec2(0.0);

vec2 SCREEN_POS_OFFSET_1ST_SCREEN = vec2(0.0);

vec2 SCREEN_POS_OFFSET_2ND_SCREEN = vec2(0.0);

vec2 VIEWPORT_SCALE = vec2(0.0);

vec2 VIEWPORT_POS = vec2(0.0);

vec2 TUBE_SCALE = vec2(0.0);

vec2 TUBE_DIFFUSE_SCALE = vec2(0.0);

float TUBE_DIFFUSE_ASPECT = 0.0;

vec2 TUBE_DIFFUSE_SCALE_1ST_SCREEN = vec2(0.0);

vec2 TUBE_DIFFUSE_SCALE_2ND_SCREEN = vec2(0.0);

vec2 FRAME_SCALE = vec2(0.0);

vec2 BEZEL_OUTSIDE_SCALE = vec2(0.0);

vec2 BACKGROUND_SCALE = vec2(0.0);

vec2 LED_SCALE = vec2(0.0);

vec2 DEVICE_SCALE = vec2(0.0);

vec2 DEVICELED_SCALE = vec2(0.0);

vec2 DECAL_SCALE = vec2(0.0);

vec2 CAB_GLASS_SCALE = vec2(0.0);

vec2 TOP_IMAGE_SCALE = vec2(0.0);

float AVERAGE_LUMA = 0.0;

float USE_VERTICAL_SCANLINES = 0.0;

float SAMPLING_SCANLINE_DIR_MULT = 0.0;

float SAMPLING_OPPOSITE_DIR_MULT = 0.0;

vec2 CORE_SIZE = vec2(0.0);

vec2 ROTATED_CORE_ORIGINAL_SIZE = vec2(0.0);

vec2 ROTATED_CORE_PREPPED_SIZE = vec2(0.0);

vec2 ROTATED_DEREZED_SIZE = vec2(0.0);

vec2 CROPPED_UNROTATED_SIZE = vec2(0.0);

vec2 CROPPED_UNROTATED_SIZE_WITH_RES_MULT = vec2(0.0);

vec2 CROPPED_ROTATED_SIZE = vec2(0.0);

vec2 CROPPED_ROTATED_SIZE_WITH_RES_MULT = vec2(0.0);

vec2 CROPPED_ROTATED_SIZE_WITH_RES_MULT_FEEDBACK = vec2(0.0);

vec2 SAMPLE_AREA_START_PIXEL_COORD = vec2(0.0);

vec2 SCREEN_SIZE = vec2(0.0);

vec2 VIEWPORT_UNSCALED_COORD = vec2(0.0);

vec2 SCREEN_COORD = vec2(0.0);

vec2 TUBE_COORD = vec2(0.0);

vec2 TUBE_DIFFUSE_COORD = vec2(0.0);

vec2 TUBE_DIFFUSE_COORD_MIXED_POS = vec2(0.0);

vec2 BEZEL_OUTSIDE_COORD = vec2(0.0);

vec2 BACKGROUND_COORD = vec2(0.0);

vec2 DEVICE_COORD = vec2(0.0);

vec2 DEVICELED_COORD = vec2(0.0);

vec2 LED_COORD = vec2(0.0);

vec2 DECAL_COORD = vec2(0.0);

vec2 CAB_GLASS_COORD = vec2(0.0);

vec2 TOP_IMAGE_COORD = vec2(0.0);

vec2 SCREEN_CURVED_COORD = vec2(0.0);

vec2 TUBE_CURVED_COORD = vec2(0.0);

vec2 TUBE_DIFFUSE_CURVED_COORD = vec2(0.0);

vec2 BEZEL_OUTSIDE_CURVED_COORD = vec2(0.0);

vec2 FRAME_OUTSIDE_CURVED_COORD = vec2(0.0);

vec2 BACKGROUND_CURVED_COORD = vec2(0.0);

vec2 LED_CURVED_COORD = vec2(0.0);

vec2 DEVICE_CURVED_COORD = vec2(0.0);

vec2 DEVICELED_CURVED_COORD = vec2(0.0);

vec2 DECAL_CURVED_COORD = vec2(0.0);

vec2 CAB_GLASS_CURVED_COORD = vec2(0.0);

vec2 TOP_IMAGE_CURVED_COORD = vec2(0.0);

float HSM_RESOLUTION_DEBUG_ON = 0.0;

layout(std140) uniform UBO_block_0Fragment { UBO _group_0_binding_0_fs; };

float HSM_GLOBAL_GRAPHICS_BRIGHTNESS = 0.0;

float HSM_STATIC_LAYERS_GAMMA = 0.0;

float HSM_AMBIENT_LIGHTING_OPACITY = 0.0;

float HSM_AMBIENT1_OPACITY = 0.0;

float HSM_AMBIENT2_OPACITY = 0.0;

float HSM_AMBIENT_LIGHTING_SWAP_IMAGE_MODE = 0.0;

float HSM_SINDEN_BORDER_ON = 0.0;

float HSM_SINDEN_BORDER_BRIGHTNESS = 0.0;

float HSM_SINDEN_BORDER_THICKNESS = 0.0;

float HSM_SINDEN_BORDER_EMPTY_TUBE_COMPENSATION = 0.0;

float HSM_VIEWPORT_ZOOM = 0.0;

float HSM_VIEWPORT_ZOOM_MASK = 0.0;

float HSM_VIEWPORT_POSITION_X = 0.0;

float HSM_VIEWPORT_POSITION_Y = 0.0;

float HSM_FLIP_VIEWPORT_VERTICAL = 0.0;

float HSM_FLIP_VIEWPORT_HORIZONTAL = 0.0;

float HSM_FLIP_CORE_VERTICAL = 0.0;

float HSM_FLIP_CORE_HORIZONTAL = 0.0;

float HSM_ROTATE_CORE_IMAGE = 0.0;

float HSM_ASPECT_RATIO_ORIENTATION = 0.0;

float HSM_ASPECT_RATIO_MODE = 0.0;

float HSM_ASPECT_RATIO_EXPLICIT = 0.0;

float HSM_VERTICAL_PRESET = 0.0;

float HSM_INT_SCALE_MAX_HEIGHT = 0.0;

float HSM_NON_INTEGER_SCALE = 0.0;

float HSM_USE_PHYSICAL_SIZE_FOR_NON_INTEGER = 0.0;

float HSM_PHYSICAL_MONITOR_ASPECT_RATIO = 0.0;

float HSM_PHYSICAL_MONITOR_DIAGONAL_SIZE = 0.0;

float HSM_PHYSICAL_SIM_TUBE_DIAGONAL_SIZE = 0.0;

float HSM_USE_IMAGE_FOR_PLACEMENT = 0.0;

float HSM_PLACEMENT_IMAGE_USE_HORIZONTAL = 0.0;

float HSM_PLACEMENT_IMAGE_MODE = 0.0;

float HSM_NON_INTEGER_SCALE_OFFSET = 0.0;

float HSM_USE_SNAP_TO_CLOSEST_INT_SCALE = 0.0;

float HSM_SNAP_TO_CLOSEST_INT_SCALE_TOLERANCE = 0.0;

float HSM_SCREEN_POSITION_X = 0.0;

float HSM_SCREEN_POSITION_Y = 0.0;

float HSM_CROP_MODE = 0.0;

float HSM_CROP_PERCENT_ZOOM = 0.0;

float HSM_CROP_PERCENT_TOP = 0.0;

float HSM_CROP_PERCENT_BOTTOM = 0.0;

float HSM_CROP_PERCENT_LEFT = 0.0;

float HSM_CROP_PERCENT_RIGHT = 0.0;

float HSM_CROP_BLACK_THRESHOLD = 0.0;

float HSM_CORE_RES_SAMPLING_MULT_SCANLINE_DIR = 0.0;

float HSM_DOWNSAMPLE_BLUR_SCANLINE_DIR = 0.0;

float HSM_CORE_RES_SAMPLING_MULT_OPPOSITE_DIR = 0.0;

float HSM_DOWNSAMPLE_BLUR_OPPOSITE_DIR = 0.0;

float HSM_SCANLINE_DIRECTION = 0.0;

float HSM_USE_GEOM = 0.0;

float HSM_CURVATURE_MODE = 0.0;

float HSM_CURVATURE_3D_RADIUS = 0.0;

float HSM_CURVATURE_3D_VIEW_DIST = 0.0;

float HSM_CURVATURE_3D_TILT_ANGLE_X = 0.0;

float HSM_CURVATURE_3D_TILT_ANGLE_Y = 0.0;

float HSM_CRT_CURVATURE_SCALE = 0.0;

float HSM_CACHE_GRAPHICS_ON = 0.0;

float HSM_CACHE_UPDATE_INDICATOR_MODE = 0.0;

float HSM_AB_COMPARE_SHOW_MODE = 0.0;

float HSM_AB_COMPARE_AREA = 0.0;

float HSM_AB_COMPARE_SPLIT_POSITION = 0.0;

float HSM_AB_COMPARE_FREEZE_CRT_TUBE = 0.0;

float HSM_AB_COMPARE_FREEZE_GRAPHICS = 0.0;

float HSM_SHOW_PASS_INDEX = 0.0;

float HSM_SHOW_PASS_APPLY_SCREEN_COORD = 0.0;

float HSM_SHOW_PASS_ALPHA = 0.0;

float HSM_SCREEN_VIGNETTE_DUALSCREEN_VIS_MODE = 0.0;

float HSM_MONOCHROME_DUALSCREEN_VIS_MODE = 0.0;

float HSM_TUBE_DIFFUSE_MODE = 0.0;

float HSM_TUBE_DIFFUSE_IMAGE_AMOUNT = 0.0;

float HSM_TUBE_DIFFUSE_IMAGE_DUALSCREEN_VIS_MODE = 0.0;

float HSM_TUBE_DIFFUSE_IMAGE_COLORIZE_ON = 0.0;

float HSM_TUBE_DIFFUSE_IMAGE_HUE = 0.0;

float HSM_TUBE_DIFFUSE_IMAGE_SATURATION = 0.0;

float HSM_TUBE_DIFFUSE_IMAGE_BRIGHTNESS = 0.0;

float HSM_TUBE_DIFFUSE_IMAGE_GAMMA = 0.0;

float HSM_TUBE_DIFFUSE_IMAGE_AMBIENT_LIGHTING = 0.0;

float HSM_TUBE_DIFFUSE_IMAGE_AMBIENT2_LIGHTING = 0.0;

float HSM_TUBE_DIFFUSE_IMAGE_SCALE = 0.0;

float HSM_TUBE_DIFFUSE_IMAGE_SCALE_X = 0.0;

float HSM_TUBE_DIFFUSE_IMAGE_ROTATION = 0.0;

float HSM_TUBE_SHADOW_IMAGE_ON = 0.0;

float HSM_TUBE_SHADOW_IMAGE_OPACITY = 0.0;

float HSM_TUBE_SHADOW_IMAGE_POS_X = 0.0;

float HSM_TUBE_SHADOW_IMAGE_POS_Y = 0.0;

float HSM_TUBE_SHADOW_IMAGE_SCALE_X = 0.0;

float HSM_TUBE_SHADOW_IMAGE_SCALE_Y = 0.0;

float HSM_TUBE_SHADOW_CURVATURE_SCALE = 0.0;

float HSM_TUBE_STATIC_REFLECTION_IMAGE_ON = 0.0;

float HSM_TUBE_STATIC_REFLECTION_IMAGE_DUALSCREEN_VIS_MODE = 0.0;

float HSM_TUBE_STATIC_REFLECTION_IMAGE_OPACITY = 0.0;

float HSM_TUBE_STATIC_OPACITY_DIFFUSE_MULTIPLY = 0.0;

float HSM_TUBE_STATIC_BLACK_LEVEL = 0.0;

float HSM_TUBE_STATIC_AMBIENT_LIGHTING = 0.0;

float HSM_TUBE_STATIC_AMBIENT2_LIGHTING = 0.0;

float HSM_TUBE_STATIC_SCALE = 0.0;

float HSM_TUBE_STATIC_SCALE_X = 0.0;

float HSM_TUBE_STATIC_POS_X = 0.0;

float HSM_TUBE_STATIC_POS_Y = 0.0;

float HSM_TUBE_STATIC_SHADOW_OPACITY = 0.0;

float HSM_TUBE_STATIC_DITHER_SAMPLES = 0.0;

float HSM_TUBE_STATIC_DITHER_DISTANCE = 0.0;

float HSM_TUBE_STATIC_DITHER_AMOUNT = 0.0;

float HSM_TUBE_OPACITY = 0.0;

float HSM_TUBE_COLORED_GEL_IMAGE_ON = 0.0;

float HSM_TUBE_COLORED_GEL_IMAGE_SCALE = 0.0;

float HSM_TUBE_COLORED_GEL_IMAGE_FLIP_HORIZONTAL = 0.0;

float HSM_TUBE_COLORED_GEL_IMAGE_FLIP_VERTICAL = 0.0;

float HSM_TUBE_COLORED_GEL_IMAGE_DUALSCREEN_VIS_MODE = 0.0;

float HSM_TUBE_COLORED_GEL_IMAGE_MULTIPLY_AMOUNT = 0.0;

float HSM_TUBE_COLORED_GEL_IMAGE_ADDITIVE_AMOUNT = 0.0;

float HSM_TUBE_COLORED_GEL_IMAGE_NORMAL_AMOUNT = 0.0;

float HSM_TUBE_COLORED_GEL_IMAGE_TRANSPARENCY_THRESHOLD = 0.0;

float HSM_TUBE_COLORED_GEL_IMAGE_NORMAL_BRIGHTNESS = 0.0;

float HSM_TUBE_COLORED_GEL_IMAGE_NORMAL_VIGNETTE = 0.0;

float HSM_TUBE_COLORED_GEL_IMAGE_FAKE_SCANLINE_AMOUNT = 0.0;

float HSM_TUBE_COLORED_GEL_IMAGE_AMBIENT_LIGHTING = 0.0;

float HSM_TUBE_COLORED_GEL_IMAGE_AMBIENT2_LIGHTING = 0.0;

float HSM_SHOW_CRT_ON_TOP_OF_COLORED_GEL = 0.0;

float HSM_DUALSCREEN_MODE = 0.0;

float HSM_DUALSCREEN_CORE_IMAGE_SPLIT_MODE = 0.0;

float HSM_DUALSCREEN_CORE_IMAGE_SWAP_SCREENS = 0.0;

float HSM_DUALSCREEN_CORE_IMAGE_SPLIT_OFFSET = 0.0;

float HSM_DUALSCREEN_VIEWPORT_SPLIT_LOCATION = 0.0;

float HSM_DUALSCREEN_SHIFT_POSITION_WITH_SCALE = 0.0;

float HSM_DUALSCREEN_POSITION_OFFSET_BETWEEN_SCREENS = 0.0;

float HSM_2ND_SCREEN_ASPECT_RATIO_MODE = 0.0;

float HSM_2ND_SCREEN_INDEPENDENT_SCALE = 0.0;

float HSM_2ND_SCREEN_SCALE_OFFSET = 0.0;

float HSM_2ND_SCREEN_POS_X = 0.0;

float HSM_2ND_SCREEN_POS_Y = 0.0;

float HSM_2ND_SCREEN_CROP_PERCENT_ZOOM = 0.0;

float HSM_2ND_SCREEN_CROP_PERCENT_TOP = 0.0;

float HSM_2ND_SCREEN_CROP_PERCENT_BOTTOM = 0.0;

float HSM_2ND_SCREEN_CROP_PERCENT_LEFT = 0.0;

float HSM_2ND_SCREEN_CROP_PERCENT_RIGHT = 0.0;

float HSM_SCREEN_REFLECTION_SCALE = 0.0;

float HSM_SCREEN_REFLECTION_POS_X = 0.0;

float HSM_SCREEN_REFLECTION_POS_Y = 0.0;

float HSM_AMBIENT1_HUE = 0.0;

float HSM_AMBIENT1_SATURATION = 0.0;

float HSM_AMBIENT1_VALUE = 0.0;

float HSM_AMBIENT1_CONTRAST = 0.0;

float HSM_AMBIENT1_SCALE_KEEP_ASPECT = 0.0;

float HSM_AMBIENT1_SCALE_INHERIT_MODE = 0.0;

float HSM_AMBIENT1_SCALE = 0.0;

float HSM_AMBIENT1_SCALE_X = 0.0;

float HSM_AMBIENT1_ROTATE = 0.0;

float HSM_AMBIENT1_MIRROR_HORZ = 0.0;

float HSM_AMBIENT1_POS_INHERIT_MODE = 0.0;

float HSM_AMBIENT1_POSITION_X = 0.0;

float HSM_AMBIENT1_POSITION_Y = 0.0;

float HSM_AMBIENT1_DITHERING_SAMPLES = 0.0;

float HSM_AMBIENT2_HUE = 0.0;

float HSM_AMBIENT2_SATURATION = 0.0;

float HSM_AMBIENT2_VALUE = 0.0;

float HSM_AMBIENT2_CONTRAST = 0.0;

float HSM_AMBIENT2_SCALE_KEEP_ASPECT = 0.0;

float HSM_AMBIENT2_SCALE_INHERIT_MODE = 0.0;

float HSM_AMBIENT2_SCALE = 0.0;

float HSM_AMBIENT2_SCALE_X = 0.0;

float HSM_AMBIENT2_ROTATE = 0.0;

float HSM_AMBIENT2_MIRROR_HORZ = 0.0;

float HSM_AMBIENT2_POS_INHERIT_MODE = 0.0;

float HSM_AMBIENT2_POSITION_X = 0.0;

float HSM_AMBIENT2_POSITION_Y = 0.0;

float HSM_BZL_OPACITY = 0.0;

float HSM_BZL_BLEND_MODE = 0.0;

float HSM_BZL_WIDTH = 0.0;

float HSM_BZL_HEIGHT = 0.0;

float HSM_BZL_INNER_CORNER_RADIUS_SCALE = 0.0;

float HSM_CRT_SCREEN_BLEND_MODE = 0.0;

float HSM_POTATO_SHOW_BG_OVER_SCREEN = 0.0;

float HSM_BG_BLEND_MODE = 0.0;

float HSM_POTATO_COLORIZE_CRT_WITH_BG = 0.0;

float HSM_POTATO_COLORIZE_BRIGHTNESS = 0.0;

float HSM_BG_OPACITY = 0.0;

float HSM_BG_BRIGHTNESS = 0.0;

float SOURCE_MATTE_PREMULTIPLIED = 0.0;

float SOURCE_MATTE_WHITE = 0.0;

float SOURCE_MATTE_NONE = 0.0;

float BLEND_MODE_OFF = 0.0;

float BLEND_MODE_NORMAL = 0.0;

float BLEND_MODE_ADD = 0.0;

float BLEND_MODE_MULTIPLY = 0.0;

float CURVATURE_MODE_OFF = 0.0;

float CURVATURE_MODE_2D = 0.0;

float CURVATURE_MODE_2D_CYLINDER = 0.0;

float CURVATURE_MODE_3D_1_ = 0.0;

float CURVATURE_MODE_3D_2_ = 0.0;

float CURVATURE_MODE_3D_CYLINDER = 0.0;

vec4 FragColor = vec4(0.0);

vec2 vTexCoord_1 = vec2(0.0);

uniform highp sampler2D _group_0_binding_2_fs;

uniform highp sampler2D _group_0_binding_1_fs;

uniform highp sampler2D _group_0_binding_3_fs;

smooth in vec2 _vs2fs_location0;
layout(location = 0) out vec4 _fs2p_location0;

vec4 HSM_GetCacheSampleRange_u0028_f1_u003b_f1_u003b(inout float column_index, inout float row_index) {
    float num_rows = 0.0;
    float num_columns = 0.0;
    float range_width = 0.0;
    float range_height = 0.0;
    float zero_based_row_index = 0.0;
    float zero_based_column_index = 0.0;
    vec4 out_sample_range = vec4(0.0);
    num_rows = 8.0;
    num_columns = 8.0;
    float _e589 = num_columns;
    range_width = (1.0 / _e589);
    float _e591 = num_rows;
    range_height = (1.0 / _e591);
    float _e593 = row_index;
    zero_based_row_index = (_e593 - 1.0);
    float _e595 = column_index;
    zero_based_column_index = (_e595 - 1.0);
    out_sample_range = vec4(0.0, 0.0, 0.0, 0.0);
    float _e597 = zero_based_column_index;
    float _e598 = range_width;
    out_sample_range[0u] = (_e597 * _e598);
    float _e601 = zero_based_row_index;
    float _e602 = range_height;
    out_sample_range[1u] = (_e601 * _e602);
    float _e606 = out_sample_range[0u];
    float _e607 = range_width;
    out_sample_range[2u] = (_e606 + _e607);
    float _e611 = out_sample_range[1u];
    float _e612 = range_height;
    out_sample_range[3u] = (_e611 + _e612);
    vec4 _e615 = out_sample_range;
    return _e615;
}

vec2 HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(inout float column_index_1, inout float row_index_1) {
    float num_rows_1 = 0.0;
    float num_columns_1 = 0.0;
    float range_width_1 = 0.0;
    float range_height_1 = 0.0;
    vec4 sample_range = vec4(0.0);
    float param = 0.0;
    float param_1 = 0.0;
    num_rows_1 = 8.0;
    num_columns_1 = 8.0;
    float _e589 = num_columns_1;
    range_width_1 = (1.0 / _e589);
    float _e591 = num_rows_1;
    range_height_1 = (1.0 / _e591);
    float _e593 = column_index_1;
    param = _e593;
    float _e594 = row_index_1;
    param_1 = _e594;
    vec4 _e595 = HSM_GetCacheSampleRange_u0028_f1_u003b_f1_u003b(param, param_1);
    sample_range = _e595;
    float _e597 = sample_range[0u];
    float _e598 = range_width_1;
    float _e602 = sample_range[1u];
    float _e603 = range_height_1;
    return vec2((_e597 + (_e598 / 2.0)), (_e602 + (_e603 / 2.0)));
}

vec2 HSM_GetRotatedCoreOriginalSize_u0028_() {
    float _e580 = HSM_ROTATE_CORE_IMAGE;
    vec4 _e583 = _group_0_binding_0_fs.OriginalSize;
    float _e586 = HSM_ROTATE_CORE_IMAGE;
    vec4 _e590 = _group_0_binding_0_fs.OriginalSize;
    return ((_e583.yx * abs(_e580)) + (_e590.xy * (1.0 - abs(_e586))));
}

vec2 HSM_GetRotatedDerezedSize_u0028_() {
    float _e580 = HSM_ROTATE_CORE_IMAGE;
    vec4 _e583 = _group_0_binding_0_fs.DerezedPassSize;
    float _e586 = HSM_ROTATE_CORE_IMAGE;
    vec4 _e590 = _group_0_binding_0_fs.DerezedPassSize;
    return ((_e583.yx * abs(_e580)) + (_e590.xy * (1.0 - abs(_e586))));
}

float HSM_GetAverageLuma_u0028_s21_u003b_vf2_u003b(highp sampler2D Source, inout vec2 SourceSize) {
    float m = 0.0;
    float luma_total = 0.0;
    float num_samples = 0.0;
    float sample_dist = 0.0;
    vec4 tex_sample = vec4(0.0);
    float i = 0.0;
    float j = 0.0;
    float _e592 = _group_0_binding_0_fs.SourceSize[0u];
    float _e596 = _group_0_binding_0_fs.SourceSize[1u];
    m = max(log2(_e592), log2(_e596));
    float _e599 = m;
    m = max((_e599 - 1.0), 1.0);
    luma_total = 0.0;
    num_samples = 5.0;
    float _e602 = num_samples;
    sample_dist = (1.0 / (_e602 - 1.0));
    tex_sample = vec4(0.0, 0.0, 0.0, 0.0);
    i = 0.0;
    bool loop_init = true;
    while(true) {
        if (!loop_init) {
            float _e634 = i;
            i = (_e634 + 1.0);
        }
        loop_init = false;
        float _e605 = i;
        float _e606 = num_samples;
        if ((_e605 <= _e606)) {
            j = 0.0;
            bool loop_init_1 = true;
            while(true) {
                if (!loop_init_1) {
                    float _e632 = j;
                    j = (_e632 + 1.0);
                }
                loop_init_1 = false;
                float _e608 = j;
                float _e609 = num_samples;
                if ((_e608 <= _e609)) {
                    float _e611 = sample_dist;
                    float _e612 = i;
                    float _e614 = sample_dist;
                    float _e615 = j;
                    float _e618 = m;
                    vec4 _e619 = textureLod(Source, vec2(vec2((_e611 * _e612), (_e614 * _e615))), _e618);
                    tex_sample = _e619;
                    float _e621 = tex_sample[0u];
                    float _e623 = tex_sample[1u];
                    float _e626 = tex_sample[1u];
                    float _e630 = luma_total;
                    luma_total = (_e630 + max(0.0, (((_e621 + _e623) + _e626) / 3.0)));
                    continue;
                } else {
                    break;
                }
            }
            continue;
        } else {
            break;
        }
    }
    float _e636 = luma_total;
    float _e638 = num_samples;
    float _e639 = num_samples;
    luma_total = pow(((0.57735026 * _e636) / (_e638 * _e639)), 0.6);
    float _e643 = luma_total;
    return _e643;
}

int HSM_IsCoordIn2DRange_u0028_vf2_u003b_vf4_u003b(inout vec2 in_coord, inout vec4 in_2d_range) {
    bool phi_2652_ = false;
    bool phi_2660_ = false;
    bool phi_2668_ = false;
    float _e583 = in_coord[0u];
    float _e585 = in_2d_range[0u];
    bool _e586 = (_e583 > _e585);
    phi_2652_ = _e586;
    if (_e586) {
        float _e588 = in_coord[1u];
        float _e590 = in_2d_range[1u];
        phi_2652_ = (_e588 > _e590);
    }
    bool _e593 = phi_2652_;
    phi_2660_ = _e593;
    if (_e593) {
        float _e595 = in_coord[0u];
        float _e597 = in_2d_range[2u];
        phi_2660_ = (_e595 < _e597);
    }
    bool _e600 = phi_2660_;
    phi_2668_ = _e600;
    if (_e600) {
        float _e602 = in_coord[1u];
        float _e604 = in_2d_range[3u];
        phi_2668_ = (_e602 < _e604);
    }
    bool _e607 = phi_2668_;
    return (_e607 ? 1 : 0);
}

float HSM_GetParameterSum_u0028_() {
    float out_sum = 0.0;
    float _e583 = _group_0_binding_0_fs.FinalViewportSize[0u];
    float _e587 = _group_0_binding_0_fs.FinalViewportSize[1u];
    float _e589 = HSM_GLOBAL_GRAPHICS_BRIGHTNESS;
    float _e592 = HSM_STATIC_LAYERS_GAMMA;
    float _e594 = HSM_SINDEN_BORDER_ON;
    float _e596 = HSM_SINDEN_BORDER_THICKNESS;
    float _e598 = HSM_SINDEN_BORDER_EMPTY_TUBE_COMPENSATION;
    float _e600 = HSM_CACHE_GRAPHICS_ON;
    float _e602 = HSM_AMBIENT_LIGHTING_OPACITY;
    float _e605 = HSM_AMBIENT1_OPACITY;
    float _e608 = HSM_AMBIENT2_OPACITY;
    float _e611 = HSM_AMBIENT_LIGHTING_SWAP_IMAGE_MODE;
    float _e613 = HSM_VIEWPORT_ZOOM;
    float _e616 = HSM_VIEWPORT_POSITION_X;
    float _e619 = HSM_VIEWPORT_POSITION_Y;
    float _e622 = HSM_FLIP_VIEWPORT_VERTICAL;
    float _e624 = HSM_FLIP_VIEWPORT_HORIZONTAL;
    float _e626 = HSM_ROTATE_CORE_IMAGE;
    float _e628 = HSM_ASPECT_RATIO_ORIENTATION;
    float _e630 = HSM_ASPECT_RATIO_MODE;
    float _e632 = HSM_ASPECT_RATIO_EXPLICIT;
    float _e635 = _group_0_binding_0_fs.HSM_INT_SCALE_MODE;
    float _e637 = HSM_VERTICAL_PRESET;
    float _e639 = HSM_INT_SCALE_MAX_HEIGHT;
    float _e642 = _group_0_binding_0_fs.HSM_INT_SCALE_MULTIPLE_OFFSET;
    float _e645 = _group_0_binding_0_fs.HSM_INT_SCALE_MULTIPLE_OFFSET_LONG;
    float _e647 = HSM_NON_INTEGER_SCALE;
    float _e649 = HSM_USE_PHYSICAL_SIZE_FOR_NON_INTEGER;
    float _e651 = HSM_PHYSICAL_MONITOR_ASPECT_RATIO;
    float _e653 = HSM_PHYSICAL_MONITOR_DIAGONAL_SIZE;
    float _e655 = HSM_PHYSICAL_SIM_TUBE_DIAGONAL_SIZE;
    float _e657 = HSM_USE_IMAGE_FOR_PLACEMENT;
    float _e659 = HSM_PLACEMENT_IMAGE_USE_HORIZONTAL;
    float _e661 = HSM_PLACEMENT_IMAGE_MODE;
    float _e663 = HSM_NON_INTEGER_SCALE_OFFSET;
    float _e666 = HSM_USE_SNAP_TO_CLOSEST_INT_SCALE;
    float _e668 = HSM_SNAP_TO_CLOSEST_INT_SCALE_TOLERANCE;
    float _e670 = HSM_SCREEN_POSITION_X;
    float _e673 = HSM_SCREEN_POSITION_Y;
    float _e676 = HSM_CROP_MODE;
    float _e678 = HSM_CROP_PERCENT_ZOOM;
    float _e681 = HSM_CROP_PERCENT_TOP;
    float _e684 = HSM_CROP_PERCENT_BOTTOM;
    float _e687 = HSM_CROP_PERCENT_LEFT;
    float _e690 = HSM_CROP_PERCENT_RIGHT;
    float _e693 = HSM_CROP_BLACK_THRESHOLD;
    float _e696 = HSM_CURVATURE_MODE;
    float _e699 = _group_0_binding_0_fs.HSM_CURVATURE_2D_SCALE_LONG_AXIS;
    float _e704 = _group_0_binding_0_fs.HSM_CURVATURE_2D_SCALE_SHORT_AXIS;
    float _e708 = HSM_CURVATURE_3D_RADIUS;
    float _e711 = HSM_CURVATURE_3D_VIEW_DIST;
    float _e714 = HSM_CURVATURE_3D_TILT_ANGLE_X;
    float _e717 = HSM_CURVATURE_3D_TILT_ANGLE_Y;
    float _e720 = HSM_AB_COMPARE_AREA;
    float _e722 = HSM_AB_COMPARE_SPLIT_POSITION;
    float _e724 = HSM_AB_COMPARE_FREEZE_GRAPHICS;
    float _e727 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_FORCE_ASPECT;
    float _e730 = _group_0_binding_0_fs.HSM_TUBE_EXPLICIT_ASPECT;
    float _e733 = _group_0_binding_0_fs.HSM_TUBE_EMPTY_THICKNESS;
    float _e738 = _group_0_binding_0_fs.HSM_TUBE_EMPTY_THICKNESS_X_SCALE;
    float _e742 = _group_0_binding_0_fs.HSM_GLOBAL_CORNER_RADIUS;
    float _e745 = _group_0_binding_0_fs.HSM_TUBE_BLACK_EDGE_CORNER_RADIUS_SCALE;
    float _e750 = _group_0_binding_0_fs.HSM_TUBE_BLACK_EDGE_SHARPNESS;
    float _e755 = _group_0_binding_0_fs.HSM_TUBE_BLACK_EDGE_CURVATURE_SCALE;
    float _e760 = _group_0_binding_0_fs.HSM_TUBE_BLACK_EDGE_THICKNESS;
    float _e766 = _group_0_binding_0_fs.HSM_TUBE_BLACK_EDGE_THICKNESS_X_SCALE;
    float _e770 = HSM_DUALSCREEN_MODE;
    float _e772 = HSM_DUALSCREEN_CORE_IMAGE_SPLIT_MODE;
    float _e774 = HSM_DUALSCREEN_CORE_IMAGE_SWAP_SCREENS;
    float _e776 = HSM_DUALSCREEN_CORE_IMAGE_SPLIT_OFFSET;
    float _e779 = HSM_DUALSCREEN_VIEWPORT_SPLIT_LOCATION;
    float _e782 = HSM_DUALSCREEN_SHIFT_POSITION_WITH_SCALE;
    float _e784 = HSM_DUALSCREEN_POSITION_OFFSET_BETWEEN_SCREENS;
    float _e787 = HSM_2ND_SCREEN_ASPECT_RATIO_MODE;
    float _e789 = HSM_2ND_SCREEN_INDEPENDENT_SCALE;
    float _e791 = HSM_2ND_SCREEN_SCALE_OFFSET;
    float _e794 = HSM_2ND_SCREEN_POS_X;
    float _e797 = HSM_2ND_SCREEN_POS_Y;
    float _e800 = HSM_2ND_SCREEN_CROP_PERCENT_ZOOM;
    float _e803 = HSM_2ND_SCREEN_CROP_PERCENT_TOP;
    float _e806 = HSM_2ND_SCREEN_CROP_PERCENT_BOTTOM;
    float _e809 = HSM_2ND_SCREEN_CROP_PERCENT_LEFT;
    float _e812 = HSM_2ND_SCREEN_CROP_PERCENT_RIGHT;
    float _e815 = HSM_AMBIENT1_HUE;
    float _e818 = HSM_AMBIENT1_SATURATION;
    float _e821 = HSM_AMBIENT1_VALUE;
    float _e824 = HSM_AMBIENT1_CONTRAST;
    float _e826 = HSM_AMBIENT1_SCALE_INHERIT_MODE;
    float _e828 = HSM_AMBIENT1_SCALE;
    float _e831 = HSM_AMBIENT1_SCALE_X;
    float _e834 = HSM_AMBIENT1_ROTATE;
    float _e836 = HSM_AMBIENT1_MIRROR_HORZ;
    float _e838 = HSM_AMBIENT1_POS_INHERIT_MODE;
    float _e840 = HSM_AMBIENT1_POSITION_X;
    float _e843 = HSM_AMBIENT1_POSITION_Y;
    float _e846 = HSM_AMBIENT1_DITHERING_SAMPLES;
    float _e848 = HSM_AMBIENT2_HUE;
    float _e851 = HSM_AMBIENT2_SATURATION;
    float _e854 = HSM_AMBIENT2_VALUE;
    float _e857 = HSM_AMBIENT2_CONTRAST;
    float _e859 = HSM_AMBIENT2_SCALE_INHERIT_MODE;
    float _e861 = HSM_AMBIENT2_SCALE;
    float _e864 = HSM_AMBIENT2_SCALE_X;
    float _e867 = HSM_AMBIENT2_ROTATE;
    float _e869 = HSM_AMBIENT2_MIRROR_HORZ;
    float _e871 = HSM_AMBIENT2_POS_INHERIT_MODE;
    float _e873 = HSM_AMBIENT2_POSITION_X;
    float _e876 = HSM_AMBIENT2_POSITION_Y;
    float _e880 = _group_0_binding_0_fs.HSM_BZL_USE_INDEPENDENT_SCALE;
    float _e883 = _group_0_binding_0_fs.HSM_BZL_INDEPENDENT_SCALE;
    float _e888 = _group_0_binding_0_fs.HSM_BZL_USE_INDEPENDENT_CURVATURE;
    float _e891 = _group_0_binding_0_fs.HSM_BZL_INDEPENDENT_CURVATURE_SCALE_LONG_AXIS;
    float _e896 = _group_0_binding_0_fs.HSM_BZL_INDEPENDENT_CURVATURE_SCALE_SHORT_AXIS;
    float _e900 = HSM_BZL_OPACITY;
    float _e903 = HSM_BZL_BLEND_MODE;
    float _e905 = HSM_BZL_WIDTH;
    float _e908 = HSM_BZL_HEIGHT;
    float _e912 = _group_0_binding_0_fs.HSM_BZL_SCALE_OFFSET;
    float _e917 = _group_0_binding_0_fs.HSM_BZL_INNER_CURVATURE_SCALE;
    float _e921 = HSM_BZL_INNER_CORNER_RADIUS_SCALE;
    out_sum = ((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((0.0 + _e583) + _e587) + (_e589 * 100.0)) + _e592) + _e594) + _e596) + _e598) + _e600) + (_e602 * 100.0)) + (_e605 * 100.0)) + (_e608 * 100.0)) + _e611) + (_e613 * 100.0)) + (_e616 * 1000.0)) + (_e619 * 1000.0)) + _e622) + _e624) + _e626) + _e628) + _e630) + _e632) + _e635) + _e637) + _e639) + _e642) + _e645) + _e647) + _e649) + _e651) + _e653) + _e655) + _e657) + _e659) + _e661) + (_e663 * 100.0)) + _e666) + _e668) + (_e670 * 1000.0)) + (_e673 * 1000.0)) + _e676) + (_e678 * 100.0)) + (_e681 * 100.0)) + (_e684 * 100.0)) + (_e687 * 100.0)) + (_e690 * 100.0)) + (_e693 * 100.0)) + _e696) + ((_e699 / 100.0) * 100.0)) + ((_e704 / 100.0) * 100.0)) + (_e708 * 100.0)) + (_e711 * 100.0)) + (_e714 * 100.0)) + (_e717 * 100.0)) + _e720) + _e722) + _e724) + _e727) + _e730) + ((0.7 * _e733) / 100.0)) + (_e738 / 100.0)) + _e742) + ((_e745 / 100.0) * 100.0)) + ((_e750 / 100.0) * 100.0)) + ((_e755 / 100.0) * 100.0)) + (((0.7 * _e760) / 100.0) * 100.0)) + ((_e766 / 100.0) * 100.0)) + _e770) + _e772) + _e774) + (_e776 * 1000.0)) + (_e779 * 1000.0)) + _e782) + (_e784 * 1000.0)) + _e787) + _e789) + (_e791 * 100.0)) + (_e794 * 1000.0)) + (_e797 * 1000.0)) + (_e800 * 100.0)) + (_e803 * 100.0)) + (_e806 * 100.0)) + (_e809 * 100.0)) + (_e812 * 100.0)) + (_e815 * 360.0)) + (_e818 * 100.0)) + (_e821 * 100.0)) + _e824) + _e826) + (_e828 * 100.0)) + (_e831 * 100.0)) + _e834) + _e836) + _e838) + (_e840 * 1000.0)) + (_e843 * 1000.0)) + _e846) + (_e848 * 360.0)) + (_e851 * 100.0)) + (_e854 * 100.0)) + _e857) + _e859) + (_e861 * 100.0)) + (_e864 * 100.0)) + _e867) + _e869) + _e871) + (_e873 * 1000.0)) + (_e876 * 1000.0)) + _e880) + ((_e883 / 100.0) * 100.0)) + _e888) + ((_e891 / 100.0) * 100.0)) + ((_e896 / 100.0) * 100.0)) + (_e900 * 100.0)) + _e903) + (_e905 / 0.0008624)) + (_e908 / 0.0008732)) + ((_e912 / 100.0) * 100.0)) + ((_e917 / 100.0) * 100.0)) + (_e921 * 100.0));
    float _e924 = out_sum;
    return _e924;
}

vec2 HSM_GetScreenScaleFor2ndScreen_u0028_vf2_u003b_f1_u003b(inout vec2 screen_scale, inout float screen_aspect) {
    vec2 out_screen_scale = vec2(0.0);
    float output_aspect = 0.0;
    vec2 _e584 = screen_scale;
    out_screen_scale = _e584;
    float _e587 = _group_0_binding_0_fs.FinalViewportSize[0u];
    float _e590 = _group_0_binding_0_fs.FinalViewportSize[1u];
    output_aspect = (_e587 / _e590);
    float _e592 = HSM_2ND_SCREEN_INDEPENDENT_SCALE;
    if ((_e592 == 1.0)) {
        float _e594 = screen_aspect;
        float _e595 = output_aspect;
        out_screen_scale = (vec2((_e594 / _e595), 1.0) * 0.4148);
    } else {
        float _e600 = screen_scale[1u];
        float _e601 = screen_aspect;
        float _e602 = output_aspect;
        out_screen_scale = (vec2((_e601 / _e602), 1.0) * _e600);
    }
    float _e606 = HSM_2ND_SCREEN_SCALE_OFFSET;
    vec2 _e607 = out_screen_scale;
    out_screen_scale = (_e607 * _e606);
    vec2 _e609 = out_screen_scale;
    return _e609;
}

float HSM_GetCoreImageSplitDirection_u0028_() {
    float core_image_split_direction = 0.0;
    core_image_split_direction = 1.0;
    float _e581 = HSM_DUALSCREEN_CORE_IMAGE_SPLIT_MODE;
    if ((_e581 == 0.0)) {
        float _e583 = HSM_DUALSCREEN_MODE;
        if ((_e583 == 1.0)) {
            core_image_split_direction = 1.0;
        }
        float _e585 = HSM_DUALSCREEN_MODE;
        if ((_e585 == 2.0)) {
            core_image_split_direction = 2.0;
        }
    } else {
        float _e587 = HSM_DUALSCREEN_CORE_IMAGE_SPLIT_MODE;
        core_image_split_direction = _e587;
    }
    float _e588 = core_image_split_direction;
    return _e588;
}

vec2 HSM_GetScreenCorePreppedSize_u0028_f1_u003b(inout float screen_index) {
    vec2 core_prepped_size = vec2(0.0);
    vec4 _e583 = _group_0_binding_0_fs.DerezedPassSize;
    core_prepped_size = _e583.xy;
    float _e585 = HSM_DUALSCREEN_MODE;
    if ((_e585 > 0.0)) {
        float _e587 = HSM_GetCoreImageSplitDirection_u0028_();
        if ((_e587 == 1.0)) {
            float _e590 = core_prepped_size[1u];
            core_prepped_size[1u] = (_e590 * 0.5);
        } else {
            float _e594 = core_prepped_size[0u];
            core_prepped_size[0u] = (_e594 * 0.5);
        }
    }
    vec2 _e597 = core_prepped_size;
    return _e597;
}

vec2 HSM_GetRotatedScreenCorePreppedSize_u0028_f1_u003b(inout float screen_index_1) {
    vec2 original_size = vec2(0.0);
    float param_3 = 0.0;
    float _e583 = screen_index_1;
    param_3 = _e583;
    vec2 _e584 = HSM_GetScreenCorePreppedSize_u0028_f1_u003b(param_3);
    original_size = _e584;
    float _e585 = HSM_ROTATE_CORE_IMAGE;
    vec2 _e587 = original_size;
    float _e590 = HSM_ROTATE_CORE_IMAGE;
    vec2 _e593 = original_size;
    return ((_e587.yx * abs(_e585)) + (_e593 * (1.0 - abs(_e590))));
}

vec2 HSM_GetScreenPositionOffset_u0028_vf2_u003b_vf2_u003b_f1_u003b(inout vec2 placement_image_pos, inout vec2 screen_scale_1, inout float screen_index_2) {
    float output_aspect_1 = 0.0;
    vec2 pos_offset = vec2(0.0);
    vec2 local = vec2(0.0);
    float split_offset_multiplier = 0.0;
    float _e589 = _group_0_binding_0_fs.FinalViewportSize[0u];
    float _e592 = _group_0_binding_0_fs.FinalViewportSize[1u];
    output_aspect_1 = (_e589 / _e592);
    float _e594 = HSM_USE_IMAGE_FOR_PLACEMENT;
    float _e596 = screen_index_2;
    vec2 _e599 = placement_image_pos;
    placement_image_pos = mix(vec2(0.5, 0.5), _e599, bvec2(((_e594 == 1.0) && (_e596 == 1.0))));
    float _e602 = screen_index_2;
    if ((_e602 == 1.0)) {
        float _e604 = HSM_SCREEN_POSITION_X;
        float _e605 = output_aspect_1;
        float _e607 = HSM_SCREEN_POSITION_Y;
        vec2 _e609 = placement_image_pos;
        local = (vec2((_e604 / _e605), _e607) + (_e609 - vec2(0.5)));
    } else {
        float _e613 = HSM_2ND_SCREEN_POS_X;
        float _e614 = output_aspect_1;
        float _e616 = HSM_2ND_SCREEN_POS_Y;
        local = vec2((_e613 / _e614), _e616);
    }
    vec2 _e618 = local;
    pos_offset = _e618;
    float _e619 = screen_index_2;
    split_offset_multiplier = float(((_e619 == 1.0) ? -1 : 1));
    float _e623 = HSM_DUALSCREEN_MODE;
    if ((_e623 == 1.0)) {
        float _e625 = HSM_DUALSCREEN_SHIFT_POSITION_WITH_SCALE;
        if ((_e625 == 1.0)) {
            float _e627 = HSM_DUALSCREEN_VIEWPORT_SPLIT_LOCATION;
            float _e628 = split_offset_multiplier;
            float _e630 = screen_scale_1[1u];
            float _e636 = pos_offset[1u];
            pos_offset[1u] = (_e636 + (_e627 + (((_e628 * _e630) * 1.17) / 2.0)));
        } else {
            float _e639 = split_offset_multiplier;
            float _e642 = pos_offset[1u];
            pos_offset[1u] = (_e642 + (_e639 * 0.25));
        }
        float _e645 = split_offset_multiplier;
        float _e646 = HSM_DUALSCREEN_POSITION_OFFSET_BETWEEN_SCREENS;
        float _e649 = pos_offset[1u];
        pos_offset[1u] = (_e649 + (_e645 * _e646));
    }
    float _e652 = HSM_DUALSCREEN_MODE;
    if ((_e652 == 2.0)) {
        float _e654 = HSM_DUALSCREEN_SHIFT_POSITION_WITH_SCALE;
        if ((_e654 == 1.0)) {
            float _e656 = HSM_DUALSCREEN_VIEWPORT_SPLIT_LOCATION;
            float _e657 = output_aspect_1;
            float _e659 = split_offset_multiplier;
            float _e661 = screen_scale_1[0u];
            float _e667 = pos_offset[0u];
            pos_offset[0u] = (_e667 + ((_e656 / _e657) + (((_e659 * _e661) * 1.17) / 2.0)));
        } else {
            float _e670 = split_offset_multiplier;
            float _e672 = output_aspect_1;
            float _e675 = pos_offset[0u];
            pos_offset[0u] = (_e675 + ((_e670 * 0.25) / _e672));
        }
        float _e678 = split_offset_multiplier;
        float _e679 = HSM_DUALSCREEN_POSITION_OFFSET_BETWEEN_SCREENS;
        float _e681 = output_aspect_1;
        float _e684 = pos_offset[0u];
        pos_offset[0u] = (_e684 + ((_e678 * _e679) / _e681));
    }
    vec2 _e687 = pos_offset;
    return _e687;
}

vec2 HSM_GetScreenScaleWithEdgeHeight_u0028_vf2_u003b_vf2_u003b(inout vec2 edge_thickness, inout vec2 screen_scale_2) {
    float output_aspect_ratio = 0.0;
    float aspect_ratio = 0.0;
    vec2 edge_width_height_as_scale = vec2(0.0);
    float _e587 = _group_0_binding_0_fs.FinalViewportSize[0u];
    float _e590 = _group_0_binding_0_fs.FinalViewportSize[1u];
    output_aspect_ratio = (_e587 / _e590);
    float _e593 = screen_scale_2[0u];
    float _e595 = screen_scale_2[1u];
    aspect_ratio = (_e593 / _e595);
    edge_width_height_as_scale = vec2(0.0, 0.0);
    float _e598 = edge_thickness[0u];
    float _e600 = screen_scale_2[1u];
    float _e602 = aspect_ratio;
    float _e604 = output_aspect_ratio;
    edge_width_height_as_scale[0u] = (1.0 + (((_e598 / _e600) / _e602) / _e604));
    float _e609 = edge_thickness[1u];
    float _e611 = screen_scale_2[1u];
    edge_width_height_as_scale[1u] = (1.0 + (_e609 / _e611));
    vec2 _e615 = screen_scale_2;
    vec2 _e616 = edge_width_height_as_scale;
    return (_e615 * _e616);
}

vec2 HSM_GetTubeScale_u0028_vf2_u003b_f1_u003b_vf2_u003b(inout vec2 screen_scale_3, inout float image_placement_screen_height, inout vec2 edge_thickness_1) {
    float normalized_screen_height = 0.0;
    vec2 param_4 = vec2(0.0);
    vec2 param_5 = vec2(0.0);
    float _e587 = _group_0_binding_0_fs.HSM_BZL_USE_INDEPENDENT_SCALE;
    if ((_e587 == 1.0)) {
        float _e589 = HSM_USE_IMAGE_FOR_PLACEMENT;
        if ((_e589 > 0.5)) {
            vec2 _e591 = screen_scale_3;
            float _e593 = screen_scale_3[1u];
            float _e596 = image_placement_screen_height;
            float _e599 = _group_0_binding_0_fs.HSM_BZL_INDEPENDENT_SCALE;
            screen_scale_3 = (((((_e591 / vec2(_e593)) * _e596) * _e599) / vec2(100.0)) / vec2(0.8297));
        } else {
            vec2 _e605 = screen_scale_3;
            float _e607 = screen_scale_3[1u];
            float _e611 = _group_0_binding_0_fs.HSM_BZL_INDEPENDENT_SCALE;
            screen_scale_3 = (((_e605 / vec2(_e607)) * _e611) / vec2(100.0));
        }
    }
    float _e616 = screen_scale_3[1u];
    normalized_screen_height = (_e616 / 0.8296);
    vec2 _e618 = edge_thickness_1;
    float _e619 = normalized_screen_height;
    vec2 _e623 = screen_scale_3;
    float _e625 = _group_0_binding_0_fs.HSM_BZL_SCALE_OFFSET;
    param_4 = (_e618 * vec2((0.012 * _e619)));
    param_5 = ((_e623 * _e625) / vec2(100.0));
    vec2 _e629 = HSM_GetScreenScaleWithEdgeHeight_u0028_vf2_u003b_vf2_u003b(param_4, param_5);
    return _e629;
}

vec2 GetScreenSizeWithZoom_u0028_vf2_u003b(inout vec2 screen_scale_4) {
    vec2 screen_size = vec2(0.0);
    vec4 _e583 = _group_0_binding_0_fs.FinalViewportSize;
    vec2 _e585 = screen_scale_4;
    float _e587 = HSM_VIEWPORT_ZOOM;
    screen_size = ((_e583.xy * _e585) * _e587);
    float _e590 = screen_size[0u];
    float _e593 = screen_size[1u];
    screen_size = vec2(ceil(_e590), ceil(_e593));
    vec2 _e596 = screen_size;
    return _e596;
}

float HSM_GetUseVerticalScanlines_u0028_f1_u003b(inout float screen_aspect_1) {
    float auto_use_vert_scanlines = 0.0;
    float out_scanline_direction = 0.0;
    float _e583 = screen_aspect_1;
    auto_use_vert_scanlines = float(((_e583 < 1.0) ? 1 : 0));
    out_scanline_direction = 0.0;
    float _e587 = HSM_SCANLINE_DIRECTION;
    if ((_e587 < 1.0)) {
        float _e589 = screen_aspect_1;
        out_scanline_direction = float(((_e589 < 1.0) ? 1 : 0));
    } else {
        float _e593 = HSM_SCANLINE_DIRECTION;
        if ((_e593 > 1.5)) {
            out_scanline_direction = 1.0;
        }
    }
    float _e595 = out_scanline_direction;
    return _e595;
}

vec2 HSM_GetScreenScale_u0028_f1_u003b_f1_u003b_vf2_u003b(inout float screen_aspect_2, inout float screen_height_from_image, inout vec2 cropped_size) {
    float output_aspect_ratio_1 = 0.0;
    bool viewport_is_vertical = false;
    float vertical_preset_scale_mult = 0.0;
    float screen_height = 0.0;
    float monitor_aspect_with_rotation = 0.0;
    float local_1 = 0.0;
    float monitor_height = 0.0;
    float sim_screen_height = 0.0;
    float integer_scale_multiple_vert = 0.0;
    float int_scale_remainder = 0.0;
    float local_2 = 0.0;
    float remainder_percent_of_screen_height = 0.0;
    float viewport_res_y_without_border = 0.0;
    float viewport_res_x_without_border = 0.0;
    float integer_scale_multiple_vert_1 = 0.0;
    float integer_scale_vert = 0.0;
    float integer_scale_horz_from_aspect = 0.0;
    float integer_scale_multiple_horz = 0.0;
    float final_int_scale_mode = 0.0;
    float param_6 = 0.0;
    float both_axes = 0.0;
    float integer_scale_horz = 0.0;
    bool phi_2157_ = false;
    float _e605 = HSM_ASPECT_RATIO_MODE;
    if ((_e605 > 5.5)) {
        return vec2(1.0, 1.0);
    } else {
        float _e609 = _group_0_binding_0_fs.FinalViewportSize[0u];
        float _e612 = _group_0_binding_0_fs.FinalViewportSize[1u];
        output_aspect_ratio_1 = (_e609 / _e612);
        float _e616 = _group_0_binding_0_fs.FinalViewportSize[0u];
        float _e619 = _group_0_binding_0_fs.FinalViewportSize[1u];
        viewport_is_vertical = (_e616 < _e619);
        float _e621 = HSM_VERTICAL_PRESET;
        bool _e623 = viewport_is_vertical;
        vertical_preset_scale_mult = (((_e621 > 0.5) || _e623) ? 0.42244184 : 1.0);
        float _e626 = HSM_NON_INTEGER_SCALE;
        float _e627 = vertical_preset_scale_mult;
        screen_height = (_e626 * _e627);
        float _e629 = HSM_DUALSCREEN_MODE;
        if ((_e629 > 0.0)) {
            float _e631 = screen_height;
            screen_height = (_e631 * 0.5);
        }
        float _e634 = _group_0_binding_0_fs.HSM_INT_SCALE_MODE;
        if ((_e634 == 0.0)) {
            float _e636 = HSM_USE_PHYSICAL_SIZE_FOR_NON_INTEGER;
            if ((_e636 == 1.0)) {
                float _e638 = HSM_VERTICAL_PRESET;
                bool _e640 = viewport_is_vertical;
                if (((_e638 > 0.5) || _e640)) {
                    float _e642 = HSM_PHYSICAL_MONITOR_ASPECT_RATIO;
                    local_1 = (1.0 / _e642);
                } else {
                    float _e644 = HSM_PHYSICAL_MONITOR_ASPECT_RATIO;
                    local_1 = _e644;
                }
                float _e645 = local_1;
                monitor_aspect_with_rotation = _e645;
                float _e646 = HSM_PHYSICAL_MONITOR_DIAGONAL_SIZE;
                float _e647 = monitor_aspect_with_rotation;
                float _e648 = monitor_aspect_with_rotation;
                monitor_height = (_e646 / sqrt(((_e647 * _e648) + 1.0)));
                float _e653 = HSM_PHYSICAL_SIM_TUBE_DIAGONAL_SIZE;
                float _e654 = screen_aspect_2;
                float _e655 = screen_aspect_2;
                sim_screen_height = (_e653 / sqrt(((_e654 * _e655) + 1.0)));
                float _e660 = sim_screen_height;
                float _e661 = monitor_height;
                screen_height = (0.012 + (_e660 / _e661));
            }
            float _e664 = HSM_USE_IMAGE_FOR_PLACEMENT;
            if ((_e664 == 1.0)) {
                float _e666 = screen_height_from_image;
                screen_height = _e666;
            }
            float _e667 = HSM_NON_INTEGER_SCALE_OFFSET;
            float _e668 = screen_height;
            screen_height = (_e668 * _e667);
            float _e670 = HSM_SNAP_TO_CLOSEST_INT_SCALE_TOLERANCE;
            if ((_e670 > 0.0)) {
                float _e672 = screen_height;
                float _e675 = _group_0_binding_0_fs.FinalViewportSize[1u];
                float _e678 = cropped_size[1u];
                integer_scale_multiple_vert = ((_e672 * _e675) / _e678);
                float _e680 = integer_scale_multiple_vert;
                int_scale_remainder = fract(_e680);
                float _e682 = int_scale_remainder;
                float _e683 = int_scale_remainder;
                if ((_e682 < (1.0 - _e683))) {
                    float _e686 = int_scale_remainder;
                    local_2 = _e686;
                } else {
                    float _e687 = int_scale_remainder;
                    local_2 = (1.0 - _e687);
                }
                float _e689 = local_2;
                int_scale_remainder = _e689;
                float _e690 = int_scale_remainder;
                float _e692 = cropped_size[1u];
                float _e694 = screen_height;
                float _e697 = _group_0_binding_0_fs.FinalViewportSize[1u];
                remainder_percent_of_screen_height = ((_e690 * _e692) / (_e694 * _e697));
                float _e700 = remainder_percent_of_screen_height;
                float _e701 = HSM_SNAP_TO_CLOSEST_INT_SCALE_TOLERANCE;
                if ((_e700 < _e701)) {
                    float _e703 = integer_scale_multiple_vert;
                    integer_scale_multiple_vert = roundEven(_e703);
                    float _e705 = integer_scale_multiple_vert;
                    float _e707 = cropped_size[1u];
                    float _e711 = _group_0_binding_0_fs.FinalViewportSize[1u];
                    screen_height = ((_e705 * _e707) / _e711);
                }
            }
            float _e713 = screen_aspect_2;
            float _e714 = output_aspect_ratio_1;
            float _e717 = screen_height;
            return (vec2((_e713 / _e714), 1.0) * _e717);
        }
        float _e721 = _group_0_binding_0_fs.FinalViewportSize[1u];
        float _e722 = HSM_INT_SCALE_MAX_HEIGHT;
        float _e726 = _group_0_binding_0_fs.FinalViewportSize[1u];
        viewport_res_y_without_border = (_e721 - ((1.0 - _e722) * _e726));
        float _e731 = _group_0_binding_0_fs.FinalViewportSize[0u];
        float _e732 = HSM_INT_SCALE_MAX_HEIGHT;
        float _e736 = _group_0_binding_0_fs.FinalViewportSize[0u];
        viewport_res_x_without_border = (_e731 - ((1.0 - _e732) * _e736));
        float _e739 = HSM_DUALSCREEN_MODE;
        if ((_e739 == 1.0)) {
            float _e743 = _group_0_binding_0_fs.FinalViewportSize[1u];
            float _e745 = HSM_INT_SCALE_MAX_HEIGHT;
            float _e750 = _group_0_binding_0_fs.FinalViewportSize[1u];
            viewport_res_y_without_border = ((_e743 / 2.0) - ((0.5 * (1.0 - _e745)) * _e750));
        }
        float _e753 = HSM_DUALSCREEN_MODE;
        if ((_e753 == 2.0)) {
            float _e757 = _group_0_binding_0_fs.FinalViewportSize[0u];
            float _e759 = HSM_INT_SCALE_MAX_HEIGHT;
            float _e764 = _group_0_binding_0_fs.FinalViewportSize[0u];
            float _e767 = viewport_res_x_without_border;
            viewport_res_x_without_border = (_e767 * ((_e757 / 2.0) - ((0.5 * (1.0 - _e759)) * _e764)));
        }
        bool _e769 = viewport_is_vertical;
        if (_e769) {
            float _e770 = viewport_res_x_without_border;
            float _e771 = screen_aspect_2;
            viewport_res_y_without_border = (_e770 / _e771);
        }
        float _e773 = viewport_res_y_without_border;
        float _e774 = screen_aspect_2;
        float _e778 = _group_0_binding_0_fs.FinalViewportSize[0u];
        if (((_e773 * _e774) > _e778)) {
            float _e780 = HSM_INT_SCALE_MAX_HEIGHT;
            float _e786 = _group_0_binding_0_fs.FinalViewportSize[0u];
            float _e788 = screen_aspect_2;
            viewport_res_y_without_border = (((1.0 - (2.0 * (1.0 - _e780))) * _e786) / _e788);
        }
        float _e790 = viewport_res_y_without_border;
        float _e792 = cropped_size[1u];
        float _e796 = _group_0_binding_0_fs.HSM_INT_SCALE_MULTIPLE_OFFSET;
        integer_scale_multiple_vert_1 = clamp((floor((_e790 / _e792)) + _e796), 1.0, 100.0);
        float _e799 = integer_scale_multiple_vert_1;
        float _e801 = cropped_size[1u];
        float _e805 = _group_0_binding_0_fs.FinalViewportSize[1u];
        integer_scale_vert = ((_e799 * _e801) / _e805);
        float _e807 = screen_aspect_2;
        float _e808 = output_aspect_ratio_1;
        float _e810 = integer_scale_vert;
        integer_scale_horz_from_aspect = ((_e807 / _e808) * _e810);
        float _e812 = integer_scale_horz_from_aspect;
        float _e815 = _group_0_binding_0_fs.FinalViewportSize[0u];
        float _e818 = cropped_size[0u];
        integer_scale_multiple_horz = ((_e812 * _e815) / _e818);
        float _e821 = _group_0_binding_0_fs.HSM_INT_SCALE_MODE;
        final_int_scale_mode = _e821;
        float _e823 = _group_0_binding_0_fs.HSM_INT_SCALE_MODE;
        if ((_e823 > 0.5)) {
            float _e825 = screen_aspect_2;
            param_6 = _e825;
            float _e826 = HSM_GetUseVerticalScanlines_u0028_f1_u003b(param_6);
            bool _e827 = (_e826 == 1.0);
            phi_2157_ = _e827;
            if (!(_e827)) {
                float _e830 = _group_0_binding_0_fs.HSM_INT_SCALE_MODE;
                phi_2157_ = (_e830 == 2.0);
            }
            bool _e833 = phi_2157_;
            if (_e833) {
                float _e834 = integer_scale_multiple_horz;
                integer_scale_multiple_horz = roundEven(_e834);
                final_int_scale_mode = 2.0;
            }
        }
        float _e836 = final_int_scale_mode;
        both_axes = clamp(((_e836 - 1.0) * 10000.0), 0.0, 1.0);
        float _e840 = both_axes;
        float _e841 = screen_aspect_2;
        float _e848 = _group_0_binding_0_fs.HSM_INT_SCALE_MULTIPLE_OFFSET_LONG;
        float _e850 = integer_scale_multiple_vert_1;
        integer_scale_multiple_vert_1 = (_e850 + ((_e840 * abs(clamp(((_e841 - 1.0) * 10000.0), -1.0, 0.0))) * _e848));
        float _e852 = both_axes;
        float _e853 = screen_aspect_2;
        float _e860 = _group_0_binding_0_fs.HSM_INT_SCALE_MULTIPLE_OFFSET_LONG;
        float _e862 = integer_scale_multiple_horz;
        integer_scale_multiple_horz = (_e862 + ((_e852 * abs(clamp(((_e853 - 1.0) * 10000.0), 0.0, 1.0))) * _e860));
        float _e864 = integer_scale_multiple_vert_1;
        float _e866 = cropped_size[1u];
        float _e870 = _group_0_binding_0_fs.FinalViewportSize[1u];
        integer_scale_vert = ((_e864 * _e866) / _e870);
        float _e872 = integer_scale_multiple_horz;
        float _e874 = cropped_size[0u];
        float _e878 = _group_0_binding_0_fs.FinalViewportSize[0u];
        integer_scale_horz = ((_e872 * _e874) / _e878);
        float _e880 = integer_scale_horz;
        float _e881 = integer_scale_vert;
        return vec2(_e880, _e881);
    }
}

vec3 HSM_GetScreenPlacementAndHeight_u0028_s21_u003b_f1_u003b(highp sampler2D in_sampler_2D, inout float num_samples_1) {
    float screen_top_y_pos = 0.0;
    float screen_bottom_y_pos = 0.0;
    int i_1 = 0;
    float y_pos = 0.0;
    vec4 sample_color = vec4(0.0);
    float test_value = 0.0;
    float screen_left_x_pos = 0.0;
    float screen_right_x_pos = 0.0;
    int i_2 = 0;
    float x_pos = 0.0;
    vec4 sample_color_1 = vec4(0.0);
    float test_value_1 = 0.0;
    float _e595 = HSM_USE_IMAGE_FOR_PLACEMENT;
    if ((_e595 == 1.0)) {
        screen_top_y_pos = 1.0;
        screen_bottom_y_pos = 0.0;
        i_1 = 0;
        bool loop_init_2 = true;
        while(true) {
            if (!loop_init_2) {
                int _e631 = i_1;
                i_1 = (_e631 + 1);
            }
            loop_init_2 = false;
            int _e597 = i_1;
            float _e599 = num_samples_1;
            if ((float(_e597) < _e599)) {
                int _e601 = i_1;
                float _e604 = num_samples_1;
                y_pos = (float((_e601 * 1)) / _e604);
                float _e606 = y_pos;
                vec4 _e608 = texture(in_sampler_2D, vec2(vec2(0.5, _e606)));
                sample_color = _e608;
                test_value = 0.0;
                float _e609 = HSM_PLACEMENT_IMAGE_MODE;
                if ((_e609 > 0.0)) {
                    float _e612 = sample_color[0u];
                    float _e614 = sample_color[2u];
                    float _e617 = sample_color[1u];
                    test_value = (((_e612 + _e614) + _e617) / 3.0);
                } else {
                    float _e621 = sample_color[3u];
                    test_value = (1.0 - _e621);
                }
                float _e623 = test_value;
                if ((_e623 > 0.5)) {
                    float _e625 = screen_top_y_pos;
                    float _e626 = y_pos;
                    screen_top_y_pos = min(_e625, _e626);
                    float _e628 = screen_bottom_y_pos;
                    float _e629 = y_pos;
                    screen_bottom_y_pos = max(_e628, _e629);
                }
                continue;
            } else {
                break;
            }
        }
        screen_left_x_pos = 0.75;
        screen_right_x_pos = 0.25;
        float _e633 = HSM_PLACEMENT_IMAGE_USE_HORIZONTAL;
        if ((_e633 == 1.0)) {
            i_2 = 0;
            bool loop_init_3 = true;
            while(true) {
                if (!loop_init_3) {
                    int _e670 = i_2;
                    i_2 = (_e670 + 1);
                }
                loop_init_3 = false;
                int _e635 = i_2;
                float _e637 = num_samples_1;
                if ((float(_e635) < _e637)) {
                    int _e639 = i_2;
                    float _e642 = num_samples_1;
                    x_pos = (0.25 + ((float(_e639) * 0.5) / _e642));
                    float _e645 = x_pos;
                    vec4 _e647 = texture(in_sampler_2D, vec2(vec2(_e645, 0.5)));
                    sample_color_1 = _e647;
                    test_value_1 = 0.0;
                    float _e648 = HSM_PLACEMENT_IMAGE_MODE;
                    if ((_e648 == 1.0)) {
                        float _e651 = sample_color_1[0u];
                        float _e653 = sample_color_1[2u];
                        float _e656 = sample_color_1[1u];
                        test_value_1 = (((_e651 + _e653) + _e656) / 3.0);
                    } else {
                        float _e660 = sample_color_1[3u];
                        test_value_1 = (1.0 - _e660);
                    }
                    float _e662 = test_value_1;
                    if ((_e662 > 0.5)) {
                        float _e664 = screen_left_x_pos;
                        float _e665 = x_pos;
                        screen_left_x_pos = min(_e664, _e665);
                        float _e667 = screen_right_x_pos;
                        float _e668 = x_pos;
                        screen_right_x_pos = max(_e667, _e668);
                    }
                    continue;
                } else {
                    break;
                }
            }
        }
        float _e672 = screen_left_x_pos;
        float _e673 = screen_right_x_pos;
        float _e676 = screen_top_y_pos;
        float _e677 = screen_bottom_y_pos;
        float _e680 = screen_bottom_y_pos;
        float _e681 = screen_top_y_pos;
        return vec3(((_e672 + _e673) / 2.0), ((_e676 + _e677) / 2.0), (_e680 - _e681));
    } else {
        return vec3(0.5, 0.5, 1.0);
    }
}

vec2 HSM_GetCroppedRotatedSizeWithResMult_u0028_vf2_u003b_vf2_u003b(inout vec2 cropped_rotated_size, inout vec2 sampling_mult) {
    vec2 local_3 = vec2(0.0);
    float _e583 = HSM_ROTATE_CORE_IMAGE;
    if ((abs(_e583) == 1.0)) {
        vec2 _e586 = sampling_mult;
        local_3 = _e586.yx;
    } else {
        vec2 _e588 = sampling_mult;
        local_3 = _e588;
    }
    vec2 _e589 = local_3;
    sampling_mult = _e589;
    vec2 _e590 = cropped_rotated_size;
    vec2 _e591 = sampling_mult;
    return ceil((_e590 * _e591));
}

vec2 HSM_GetResMult_u0028_f1_u003b(inout float use_vert_scanlines) {
    vec2 sampling_mult_1 = vec2(0.0);
    bool phi_2280_ = false;
    bool phi_2281_ = false;
    float _e582 = HSM_CORE_RES_SAMPLING_MULT_SCANLINE_DIR;
    float _e583 = HSM_CORE_RES_SAMPLING_MULT_OPPOSITE_DIR;
    sampling_mult_1 = vec2(_e582, _e583);
    float _e585 = use_vert_scanlines;
    float _e587 = HSM_ROTATE_CORE_IMAGE;
    bool _e589 = ((_e585 == 1.0) && (_e587 == 0.0));
    phi_2281_ = _e589;
    if (!(_e589)) {
        float _e591 = use_vert_scanlines;
        bool _e592 = (_e591 == 0.0);
        phi_2280_ = _e592;
        if (_e592) {
            float _e593 = HSM_ROTATE_CORE_IMAGE;
            phi_2280_ = (abs(_e593) == 1.0);
        }
        bool _e597 = phi_2280_;
        phi_2281_ = _e597;
    }
    bool _e599 = phi_2281_;
    if (_e599) {
        vec2 _e600 = sampling_mult_1;
        sampling_mult_1 = _e600.yx;
    }
    vec2 _e602 = sampling_mult_1;
    return _e602;
}

float HSM_GetIsCorePreppedSizeVertical_u0028_f1_u003b(inout float screen_index_3) {
    vec2 rotated_original_size = vec2(0.0);
    float param_8 = 0.0;
    float aspect_ratio_1 = 0.0;
    float _e584 = screen_index_3;
    param_8 = _e584;
    vec2 _e585 = HSM_GetRotatedScreenCorePreppedSize_u0028_f1_u003b(param_8);
    rotated_original_size = _e585;
    float _e587 = rotated_original_size[0u];
    float _e589 = rotated_original_size[1u];
    aspect_ratio_1 = (_e587 / _e589);
    float _e591 = aspect_ratio_1;
    return float(((_e591 < 1.0) ? 1 : 0));
}

bool HSM_ResolutionIsEqual_u0028_vf2_u003b_vf2_u003b(inout vec2 in_res, inout vec2 match_res) {
    vec2 _e582 = in_res;
    vec2 _e583 = match_res;
    return all(equal(_e582, _e583));
}

float HSM_GetScreenAspect_u0028_f1_u003b_vf2_u003b(inout float screen_index_4, inout vec2 cropped_size_1) {
    vec2 original_size_1 = vec2(0.0);
    vec2 rotated_original_size_1 = vec2(0.0);
    float core_aspect_ratio = 0.0;
    float core_aspect_horizontal = 0.0;
    float local_4 = 0.0;
    float horizontal_aspect = 0.0;
    vec2 atari_lynx_res = vec2(0.0);
    vec2 atari_2600_res = vec2(0.0);
    vec2 atari_2600_crop_res = vec2(0.0);
    vec2 nintendo_gameboy_advance_res = vec2(0.0);
    vec2 nintendo_gameboy_res = vec2(0.0);
    vec2 nintendo_ds_res = vec2(0.0);
    vec2 nintendo_ds_top_bottom_res = vec2(0.0);
    vec2 nintendo_ds_side_by_side_res = vec2(0.0);
    vec2 nintendo_3ds_top_res = vec2(0.0);
    vec2 nintendo_3ds_bottom_res = vec2(0.0);
    vec2 nintendo_3ds_top_bottom_res = vec2(0.0);
    vec2 nintendo_3ds_side_by_side_res = vec2(0.0);
    vec2 sega_saturn_fmv_res = vec2(0.0);
    vec2 sony_psp = vec2(0.0);
    vec2 sony_ps_fmv_res = vec2(0.0);
    vec2 sony_ps_fmv_res_2_ = vec2(0.0);
    float sony_ps_height = 0.0;
    vec2 param_9 = vec2(0.0);
    vec2 param_10 = vec2(0.0);
    vec2 param_11 = vec2(0.0);
    vec2 param_12 = vec2(0.0);
    vec2 param_13 = vec2(0.0);
    vec2 param_14 = vec2(0.0);
    vec2 param_15 = vec2(0.0);
    vec2 param_16 = vec2(0.0);
    vec2 param_17 = vec2(0.0);
    vec2 param_18 = vec2(0.0);
    vec2 param_19 = vec2(0.0);
    vec2 param_20 = vec2(0.0);
    vec2 param_21 = vec2(0.0);
    vec2 param_22 = vec2(0.0);
    vec2 param_23 = vec2(0.0);
    vec2 param_24 = vec2(0.0);
    vec2 param_25 = vec2(0.0);
    vec2 param_26 = vec2(0.0);
    vec2 param_27 = vec2(0.0);
    vec2 param_28 = vec2(0.0);
    vec2 param_29 = vec2(0.0);
    vec2 param_30 = vec2(0.0);
    vec2 param_31 = vec2(0.0);
    vec2 param_32 = vec2(0.0);
    vec2 param_33 = vec2(0.0);
    vec2 param_34 = vec2(0.0);
    vec2 param_35 = vec2(0.0);
    vec2 param_36 = vec2(0.0);
    vec2 param_37 = vec2(0.0);
    vec2 param_38 = vec2(0.0);
    float vertical_aspect = 0.0;
    float final_orientation = 0.0;
    vec2 param_39 = vec2(0.0);
    vec2 param_40 = vec2(0.0);
    vec2 param_41 = vec2(0.0);
    vec2 param_42 = vec2(0.0);
    vec2 param_43 = vec2(0.0);
    vec2 param_44 = vec2(0.0);
    vec2 param_45 = vec2(0.0);
    vec2 param_46 = vec2(0.0);
    vec2 param_47 = vec2(0.0);
    vec2 param_48 = vec2(0.0);
    float param_49 = 0.0;
    float final_aspect_ratio = 0.0;
    bool phi_2586_ = false;
    bool phi_2595_ = false;
    bool phi_2604_ = false;
    bool phi_2613_ = false;
    bool phi_2621_ = false;
    vec2 _e649 = HSM_GetRotatedCoreOriginalSize_u0028_();
    original_size_1 = _e649;
    vec2 _e650 = HSM_GetRotatedCoreOriginalSize_u0028_();
    rotated_original_size_1 = _e650;
    float _e652 = rotated_original_size_1[0u];
    float _e654 = rotated_original_size_1[1u];
    core_aspect_ratio = (_e652 / _e654);
    float _e656 = core_aspect_ratio;
    if ((_e656 < 1.0)) {
        float _e658 = core_aspect_ratio;
        local_4 = (1.0 / _e658);
    } else {
        float _e660 = core_aspect_ratio;
        local_4 = _e660;
    }
    float _e661 = local_4;
    core_aspect_horizontal = _e661;
    horizontal_aspect = 0.0;
    atari_lynx_res = vec2(160.0, 102.0);
    atari_2600_res = vec2(160.0, 228.0);
    atari_2600_crop_res = vec2(152.0, 228.0);
    nintendo_gameboy_advance_res = vec2(240.0, 160.0);
    nintendo_gameboy_res = vec2(160.0, 144.0);
    nintendo_ds_res = vec2(256.0, 192.0);
    nintendo_ds_top_bottom_res = vec2(256.0, 384.0);
    nintendo_ds_side_by_side_res = vec2(512.0, 192.0);
    nintendo_3ds_top_res = vec2(400.0, 240.0);
    nintendo_3ds_bottom_res = vec2(320.0, 240.0);
    nintendo_3ds_top_bottom_res = vec2(400.0, 480.0);
    nintendo_3ds_side_by_side_res = vec2(720.0, 240.0);
    sega_saturn_fmv_res = vec2(352.0, 480.0);
    sony_psp = vec2(480.0, 272.0);
    sony_ps_fmv_res = vec2(320.0, 480.0);
    sony_ps_fmv_res_2_ = vec2(512.0, 480.0);
    sony_ps_height = 448.0;
    float _e662 = HSM_ASPECT_RATIO_MODE;
    if ((_e662 == 0.0)) {
        float _e665 = original_size_1[1u];
        if ((_e665 > 580.0)) {
            float _e667 = core_aspect_horizontal;
            horizontal_aspect = _e667;
        } else {
            vec2 _e668 = sony_psp;
            param_9 = _e668;
            vec2 _e669 = original_size_1;
            param_10 = _e669;
            bool _e670 = HSM_ResolutionIsEqual_u0028_vf2_u003b_vf2_u003b(param_9, param_10);
            if (_e670) {
                float _e671 = core_aspect_horizontal;
                horizontal_aspect = _e671;
            } else {
                vec2 _e672 = nintendo_gameboy_advance_res;
                param_11 = _e672;
                vec2 _e673 = original_size_1;
                param_12 = _e673;
                bool _e674 = HSM_ResolutionIsEqual_u0028_vf2_u003b_vf2_u003b(param_11, param_12);
                if (_e674) {
                    float _e675 = core_aspect_horizontal;
                    horizontal_aspect = _e675;
                } else {
                    vec2 _e676 = nintendo_gameboy_res;
                    param_13 = _e676;
                    vec2 _e677 = original_size_1;
                    param_14 = _e677;
                    bool _e678 = HSM_ResolutionIsEqual_u0028_vf2_u003b_vf2_u003b(param_13, param_14);
                    if (_e678) {
                        float _e679 = core_aspect_horizontal;
                        horizontal_aspect = _e679;
                    } else {
                        vec2 _e680 = nintendo_ds_res;
                        param_15 = _e680;
                        vec2 _e681 = original_size_1;
                        param_16 = _e681;
                        bool _e682 = HSM_ResolutionIsEqual_u0028_vf2_u003b_vf2_u003b(param_15, param_16);
                        if (_e682) {
                            float _e683 = core_aspect_horizontal;
                            horizontal_aspect = _e683;
                        } else {
                            vec2 _e684 = nintendo_ds_top_bottom_res;
                            param_17 = _e684;
                            vec2 _e685 = original_size_1;
                            param_18 = _e685;
                            bool _e686 = HSM_ResolutionIsEqual_u0028_vf2_u003b_vf2_u003b(param_17, param_18);
                            if (_e686) {
                                float _e687 = core_aspect_horizontal;
                                horizontal_aspect = _e687;
                            } else {
                                vec2 _e688 = nintendo_ds_side_by_side_res;
                                param_19 = _e688;
                                vec2 _e689 = original_size_1;
                                param_20 = _e689;
                                bool _e690 = HSM_ResolutionIsEqual_u0028_vf2_u003b_vf2_u003b(param_19, param_20);
                                if (_e690) {
                                    float _e691 = core_aspect_horizontal;
                                    horizontal_aspect = _e691;
                                } else {
                                    vec2 _e692 = nintendo_3ds_top_res;
                                    param_21 = _e692;
                                    vec2 _e693 = original_size_1;
                                    param_22 = _e693;
                                    bool _e694 = HSM_ResolutionIsEqual_u0028_vf2_u003b_vf2_u003b(param_21, param_22);
                                    if (_e694) {
                                        float _e695 = core_aspect_horizontal;
                                        horizontal_aspect = _e695;
                                    } else {
                                        vec2 _e696 = nintendo_3ds_bottom_res;
                                        param_23 = _e696;
                                        vec2 _e697 = original_size_1;
                                        param_24 = _e697;
                                        bool _e698 = HSM_ResolutionIsEqual_u0028_vf2_u003b_vf2_u003b(param_23, param_24);
                                        if (_e698) {
                                            float _e699 = core_aspect_horizontal;
                                            horizontal_aspect = _e699;
                                        } else {
                                            vec2 _e700 = nintendo_3ds_top_bottom_res;
                                            param_25 = _e700;
                                            vec2 _e701 = original_size_1;
                                            param_26 = _e701;
                                            bool _e702 = HSM_ResolutionIsEqual_u0028_vf2_u003b_vf2_u003b(param_25, param_26);
                                            if (_e702) {
                                                float _e703 = core_aspect_horizontal;
                                                horizontal_aspect = _e703;
                                            } else {
                                                vec2 _e704 = nintendo_3ds_side_by_side_res;
                                                param_27 = _e704;
                                                vec2 _e705 = original_size_1;
                                                param_28 = _e705;
                                                bool _e706 = HSM_ResolutionIsEqual_u0028_vf2_u003b_vf2_u003b(param_27, param_28);
                                                if (_e706) {
                                                    float _e707 = core_aspect_horizontal;
                                                    horizontal_aspect = _e707;
                                                } else {
                                                    vec2 _e708 = atari_lynx_res;
                                                    param_29 = _e708;
                                                    vec2 _e709 = original_size_1;
                                                    param_30 = _e709;
                                                    bool _e710 = HSM_ResolutionIsEqual_u0028_vf2_u003b_vf2_u003b(param_29, param_30);
                                                    if (_e710) {
                                                        float _e711 = core_aspect_horizontal;
                                                        horizontal_aspect = _e711;
                                                    } else {
                                                        vec2 _e712 = atari_2600_res;
                                                        param_31 = _e712;
                                                        vec2 _e713 = original_size_1;
                                                        param_32 = _e713;
                                                        bool _e714 = HSM_ResolutionIsEqual_u0028_vf2_u003b_vf2_u003b(param_31, param_32);
                                                        if (_e714) {
                                                            horizontal_aspect = 1.333;
                                                        } else {
                                                            vec2 _e715 = atari_2600_crop_res;
                                                            param_33 = _e715;
                                                            vec2 _e716 = original_size_1;
                                                            param_34 = _e716;
                                                            bool _e717 = HSM_ResolutionIsEqual_u0028_vf2_u003b_vf2_u003b(param_33, param_34);
                                                            if (_e717) {
                                                                horizontal_aspect = 1.333;
                                                            } else {
                                                                vec2 _e718 = sony_ps_fmv_res;
                                                                param_35 = _e718;
                                                                vec2 _e719 = original_size_1;
                                                                param_36 = _e719;
                                                                bool _e720 = HSM_ResolutionIsEqual_u0028_vf2_u003b_vf2_u003b(param_35, param_36);
                                                                if (_e720) {
                                                                    horizontal_aspect = 1.333;
                                                                } else {
                                                                    vec2 _e721 = sony_ps_fmv_res_2_;
                                                                    param_37 = _e721;
                                                                    vec2 _e722 = original_size_1;
                                                                    param_38 = _e722;
                                                                    bool _e723 = HSM_ResolutionIsEqual_u0028_vf2_u003b_vf2_u003b(param_37, param_38);
                                                                    if (_e723) {
                                                                        horizontal_aspect = 1.333;
                                                                    } else {
                                                                        float _e725 = original_size_1[1u];
                                                                        float _e726 = sony_ps_height;
                                                                        if ((_e725 == _e726)) {
                                                                            horizontal_aspect = 1.333;
                                                                        } else {
                                                                            float _e728 = HSM_ASPECT_RATIO_EXPLICIT;
                                                                            horizontal_aspect = _e728;
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    } else {
        float _e729 = HSM_ASPECT_RATIO_MODE;
        if ((_e729 == 1.0)) {
            float _e731 = HSM_ASPECT_RATIO_EXPLICIT;
            horizontal_aspect = _e731;
        } else {
            float _e732 = HSM_ASPECT_RATIO_MODE;
            if ((_e732 == 2.0)) {
                horizontal_aspect = 1.3333;
            } else {
                float _e734 = HSM_ASPECT_RATIO_MODE;
                if ((_e734 == 3.0)) {
                    horizontal_aspect = 1.5;
                } else {
                    float _e736 = HSM_ASPECT_RATIO_MODE;
                    if ((_e736 == 4.0)) {
                        horizontal_aspect = 1.7777;
                    } else {
                        float _e738 = HSM_ASPECT_RATIO_MODE;
                        if ((_e738 == 5.0)) {
                            float _e741 = cropped_size_1[0u];
                            float _e743 = cropped_size_1[1u];
                            horizontal_aspect = (_e741 / _e743);
                        } else {
                            float _e745 = HSM_ASPECT_RATIO_MODE;
                            if ((_e745 == 6.0)) {
                                float _e749 = _group_0_binding_0_fs.FinalViewportSize[0u];
                                float _e752 = _group_0_binding_0_fs.FinalViewportSize[1u];
                                horizontal_aspect = (_e749 / _e752);
                            } else {
                                horizontal_aspect = 1.333;
                            }
                        }
                    }
                }
            }
        }
    }
    float _e754 = horizontal_aspect;
    vertical_aspect = (1.0 / _e754);
    float _e756 = HSM_ASPECT_RATIO_ORIENTATION;
    final_orientation = _e756;
    float _e757 = HSM_ASPECT_RATIO_ORIENTATION;
    if ((_e757 < 0.5)) {
        vec2 _e759 = atari_2600_res;
        param_39 = _e759;
        vec2 _e760 = original_size_1;
        param_40 = _e760;
        bool _e761 = HSM_ResolutionIsEqual_u0028_vf2_u003b_vf2_u003b(param_39, param_40);
        phi_2586_ = _e761;
        if (!(_e761)) {
            vec2 _e763 = atari_2600_crop_res;
            param_41 = _e763;
            vec2 _e764 = original_size_1;
            param_42 = _e764;
            bool _e765 = HSM_ResolutionIsEqual_u0028_vf2_u003b_vf2_u003b(param_41, param_42);
            phi_2586_ = _e765;
        }
        bool _e767 = phi_2586_;
        phi_2595_ = _e767;
        if (!(_e767)) {
            vec2 _e769 = sega_saturn_fmv_res;
            param_43 = _e769;
            vec2 _e770 = original_size_1;
            param_44 = _e770;
            bool _e771 = HSM_ResolutionIsEqual_u0028_vf2_u003b_vf2_u003b(param_43, param_44);
            phi_2595_ = _e771;
        }
        bool _e773 = phi_2595_;
        phi_2604_ = _e773;
        if (!(_e773)) {
            vec2 _e775 = sony_ps_fmv_res;
            param_45 = _e775;
            vec2 _e776 = original_size_1;
            param_46 = _e776;
            bool _e777 = HSM_ResolutionIsEqual_u0028_vf2_u003b_vf2_u003b(param_45, param_46);
            phi_2604_ = _e777;
        }
        bool _e779 = phi_2604_;
        phi_2613_ = _e779;
        if (!(_e779)) {
            vec2 _e781 = sony_ps_fmv_res_2_;
            param_47 = _e781;
            vec2 _e782 = original_size_1;
            param_48 = _e782;
            bool _e783 = HSM_ResolutionIsEqual_u0028_vf2_u003b_vf2_u003b(param_47, param_48);
            phi_2613_ = _e783;
        }
        bool _e785 = phi_2613_;
        phi_2621_ = _e785;
        if (!(_e785)) {
            float _e788 = original_size_1[1u];
            float _e789 = sony_ps_height;
            phi_2621_ = (_e788 == _e789);
        }
        bool _e792 = phi_2621_;
        if (_e792) {
            final_orientation = 1.0;
        } else {
            float _e793 = screen_index_4;
            param_49 = _e793;
            float _e794 = HSM_GetIsCorePreppedSizeVertical_u0028_f1_u003b(param_49);
            final_orientation = float(((_e794 > 0.5) ? 2 : 1));
        }
    }
    float _e798 = final_orientation;
    float _e800 = horizontal_aspect;
    float _e801 = vertical_aspect;
    final_aspect_ratio = ((_e798 < 1.5) ? _e800 : _e801);
    float _e803 = final_aspect_ratio;
    return _e803;
}

vec2 HSM_RotateCoordinate_u0028_vf2_u003b_f1_u003b(inout vec2 in_coord_1, inout float rotation) {
    float abs_rotation = 0.0;
    vec2 ctr_coord = vec2(0.0);
    float _e584 = rotation;
    if ((_e584 == 0.0)) {
        vec2 _e586 = in_coord_1;
        return _e586;
    }
    float _e587 = rotation;
    abs_rotation = abs(_e587);
    vec2 _e589 = in_coord_1;
    ctr_coord = (_e589 - vec2(0.5));
    float _e592 = abs_rotation;
    vec2 _e594 = ctr_coord;
    float _e596 = abs_rotation;
    float _e598 = abs_rotation;
    float _e601 = ctr_coord[1u];
    float _e604 = ctr_coord[0u];
    float _e608 = abs_rotation;
    float _e611 = abs_rotation;
    float _e614 = ctr_coord[1u];
    float _e616 = ctr_coord[0u];
    ctr_coord = (((_e594 * (1.0 - _e592)) + (vec2(-(_e601), _e604) * (clamp(_e596, 0.0, 1.0) * _e598))) + (vec2(_e614, -(_e616)) * (abs(clamp(_e608, -1.0, 0.0)) * _e611)));
    float _e621 = rotation;
    if ((_e621 < 0.0)) {
        vec2 _e623 = ctr_coord;
        ctr_coord = (_e623 * -1.0);
    }
    vec2 _e625 = ctr_coord;
    return (_e625 + vec2(0.5));
}

vec4 HSM_GetTexSampleFromSampleStartAndSize_u0028_s21_u003b_vf2_u003b_vf2_u003b_vf2_u003b(highp sampler2D in_sampler, inout vec2 in_screen_coord, inout vec2 sample_start_pixel_coord, inout vec2 window_size) {
    vec2 core_prepped_size_1 = vec2(0.0);
    vec2 px_coord = vec2(0.0);
    vec2 sample_coord = vec2(0.0);
    vec2 param_51 = vec2(0.0);
    float param_52 = 0.0;
    vec4 out_color = vec4(0.0);
    vec2 _e591 = HSM_GetRotatedDerezedSize_u0028_();
    core_prepped_size_1 = _e591;
    float _e592 = HSM_DUALSCREEN_MODE;
    if ((_e592 > 0.0)) {
        float _e594 = HSM_FLIP_CORE_VERTICAL;
        if ((_e594 == -1.0)) {
            float _e597 = in_screen_coord[1u];
            in_screen_coord[1u] = (1.0 - _e597);
        }
    }
    vec2 _e600 = SAMPLE_AREA_START_PIXEL_COORD;
    vec2 _e601 = in_screen_coord;
    vec2 _e602 = window_size;
    px_coord = (_e600 + (_e601 * _e602));
    vec2 _e605 = px_coord;
    vec2 _e606 = core_prepped_size_1;
    sample_coord = (_e605 / _e606);
    vec2 _e608 = sample_coord;
    param_51 = _e608;
    float _e609 = HSM_ROTATE_CORE_IMAGE;
    param_52 = _e609;
    vec2 _e610 = HSM_RotateCoordinate_u0028_vf2_u003b_f1_u003b(param_51, param_52);
    sample_coord = _e610;
    vec2 _e611 = sample_coord;
    vec4 _e612 = texture(in_sampler, vec2(_e611));
    out_color = _e612;
    vec4 _e613 = out_color;
    return _e613;
}

vec4 HSM_GetBlackOnlyCropInPixels_u0028_s21_u003b_vf2_u003b_vf2_u003b_f1_u003b_vf4_u003b(highp sampler2D in_sampler_2D_1, inout vec2 sample_start_pixel_coord_1, inout vec2 window_size_1, inout float num_samples_2, inout vec4 max_crop) {
    vec4 tex_sample_1 = vec4(0.0);
    float brightness = 0.0;
    float test_crop = 0.0;
    float crop_left_px = 0.0;
    float crop_top_px = 0.0;
    float crop_right_px = 0.0;
    float crop_bottom_px = 0.0;
    float final_crop_left_px = 0.0;
    int i_3 = 0;
    vec2 param_54 = vec2(0.0);
    vec2 param_55 = vec2(0.0);
    vec2 param_56 = vec2(0.0);
    float final_crop_top_px = 0.0;
    int i_4 = 0;
    vec2 param_57 = vec2(0.0);
    vec2 param_58 = vec2(0.0);
    vec2 param_59 = vec2(0.0);
    float final_crop_right_px = 0.0;
    int i_5 = 0;
    vec2 param_60 = vec2(0.0);
    vec2 param_61 = vec2(0.0);
    vec2 param_62 = vec2(0.0);
    float final_crop_bottom_px = 0.0;
    int i_6 = 0;
    vec2 param_63 = vec2(0.0);
    vec2 param_64 = vec2(0.0);
    vec2 param_65 = vec2(0.0);
    tex_sample_1 = vec4(0.0, 0.0, 0.0, 0.0);
    brightness = 0.0;
    test_crop = 0.0;
    float _e614 = max_crop[0u];
    crop_left_px = _e614;
    float _e616 = max_crop[1u];
    crop_top_px = _e616;
    float _e618 = max_crop[2u];
    crop_right_px = _e618;
    float _e620 = max_crop[3u];
    crop_bottom_px = _e620;
    float _e621 = crop_left_px;
    final_crop_left_px = _e621;
    float _e622 = crop_left_px;
    test_crop = _e622;
    i_3 = 0;
    bool loop_init_4 = true;
    while(true) {
        if (!loop_init_4) {
            int _e652 = i_3;
            i_3 = (_e652 + 1);
        }
        loop_init_4 = false;
        int _e623 = i_3;
        float _e625 = crop_left_px;
        if ((float(_e623) < _e625)) {
            float _e627 = test_crop;
            float _e630 = window_size_1[0u];
            param_54 = vec2(((_e627 - 0.5) / _e630), 0.5);
            vec2 _e633 = sample_start_pixel_coord_1;
            param_55 = _e633;
            vec2 _e634 = window_size_1;
            param_56 = _e634;
            vec4 _e635 = HSM_GetTexSampleFromSampleStartAndSize_u0028_s21_u003b_vf2_u003b_vf2_u003b_vf2_u003b(in_sampler_2D_1, param_54, param_55, param_56);
            tex_sample_1 = _e635;
            float _e637 = tex_sample_1[0u];
            float _e639 = tex_sample_1[1u];
            float _e642 = tex_sample_1[2u];
            brightness = ((_e637 + _e639) + _e642);
            float _e644 = brightness;
            float _e645 = HSM_CROP_BLACK_THRESHOLD;
            if ((_e644 > _e645)) {
                float _e647 = final_crop_left_px;
                float _e648 = test_crop;
                final_crop_left_px = min(_e647, _e648);
            }
            float _e650 = test_crop;
            test_crop = (_e650 - 1.0);
            continue;
        } else {
            break;
        }
    }
    float _e654 = final_crop_left_px;
    final_crop_left_px = (_e654 - 1.0);
    float _e656 = crop_top_px;
    final_crop_top_px = _e656;
    float _e657 = crop_top_px;
    test_crop = _e657;
    i_4 = 0;
    bool loop_init_5 = true;
    while(true) {
        if (!loop_init_5) {
            int _e685 = i_4;
            i_4 = (_e685 + 1);
        }
        loop_init_5 = false;
        int _e658 = i_4;
        float _e660 = crop_top_px;
        if ((float(_e658) < _e660)) {
            float _e662 = test_crop;
            float _e665 = window_size_1[1u];
            param_57 = vec2(0.5, ((_e662 - 0.5) / _e665));
            vec2 _e668 = sample_start_pixel_coord_1;
            param_58 = _e668;
            vec2 _e669 = window_size_1;
            param_59 = _e669;
            vec4 _e670 = HSM_GetTexSampleFromSampleStartAndSize_u0028_s21_u003b_vf2_u003b_vf2_u003b_vf2_u003b(in_sampler_2D_1, param_57, param_58, param_59);
            tex_sample_1 = _e670;
            float _e672 = tex_sample_1[0u];
            float _e674 = tex_sample_1[1u];
            float _e677 = tex_sample_1[2u];
            brightness = ((_e672 + _e674) + _e677);
            float _e679 = brightness;
            float _e680 = HSM_CROP_BLACK_THRESHOLD;
            if ((_e679 > _e680)) {
                float _e682 = test_crop;
                final_crop_top_px = _e682;
            }
            float _e683 = test_crop;
            test_crop = (_e683 - 1.0);
            continue;
        } else {
            break;
        }
    }
    float _e687 = final_crop_top_px;
    final_crop_top_px = (_e687 - 1.0);
    float _e689 = crop_right_px;
    final_crop_right_px = _e689;
    float _e690 = crop_right_px;
    test_crop = _e690;
    i_5 = 0;
    bool loop_init_6 = true;
    while(true) {
        if (!loop_init_6) {
            int _e721 = i_5;
            i_5 = (_e721 + 1);
        }
        loop_init_6 = false;
        int _e691 = i_5;
        float _e693 = crop_right_px;
        if ((float(_e691) < _e693)) {
            float _e696 = window_size_1[0u];
            float _e697 = test_crop;
            float _e701 = window_size_1[0u];
            param_60 = vec2((((_e696 - _e697) + 0.5) / _e701), 0.5);
            vec2 _e704 = sample_start_pixel_coord_1;
            param_61 = _e704;
            vec2 _e705 = window_size_1;
            param_62 = _e705;
            vec4 _e706 = HSM_GetTexSampleFromSampleStartAndSize_u0028_s21_u003b_vf2_u003b_vf2_u003b_vf2_u003b(in_sampler_2D_1, param_60, param_61, param_62);
            tex_sample_1 = _e706;
            float _e708 = tex_sample_1[0u];
            float _e710 = tex_sample_1[1u];
            float _e713 = tex_sample_1[2u];
            brightness = ((_e708 + _e710) + _e713);
            float _e715 = brightness;
            float _e716 = HSM_CROP_BLACK_THRESHOLD;
            if ((_e715 > _e716)) {
                float _e718 = test_crop;
                final_crop_right_px = _e718;
            }
            float _e719 = test_crop;
            test_crop = (_e719 - 1.0);
            continue;
        } else {
            break;
        }
    }
    float _e723 = final_crop_right_px;
    final_crop_right_px = (_e723 - 2.0);
    float _e725 = crop_bottom_px;
    final_crop_bottom_px = _e725;
    float _e726 = crop_bottom_px;
    test_crop = _e726;
    i_6 = 0;
    bool loop_init_7 = true;
    while(true) {
        if (!loop_init_7) {
            int _e756 = i_6;
            i_6 = (_e756 + 1);
        }
        loop_init_7 = false;
        int _e727 = i_6;
        float _e729 = crop_bottom_px;
        if ((float(_e727) < _e729)) {
            float _e732 = window_size_1[1u];
            float _e733 = test_crop;
            float _e737 = window_size_1[1u];
            param_63 = vec2(0.5, (((_e732 - _e733) + 0.5) / _e737));
            vec2 _e740 = sample_start_pixel_coord_1;
            param_64 = _e740;
            vec2 _e741 = window_size_1;
            param_65 = _e741;
            vec4 _e742 = HSM_GetTexSampleFromSampleStartAndSize_u0028_s21_u003b_vf2_u003b_vf2_u003b_vf2_u003b(in_sampler_2D_1, param_63, param_64, param_65);
            tex_sample_1 = _e742;
            float _e744 = tex_sample_1[0u];
            float _e746 = tex_sample_1[1u];
            float _e749 = tex_sample_1[2u];
            brightness = ((_e744 + _e746) + _e749);
            float _e751 = brightness;
            if ((_e751 > 0.0)) {
                float _e753 = test_crop;
                final_crop_bottom_px = _e753;
            }
            float _e754 = test_crop;
            test_crop = (_e754 - 1.0);
            continue;
        } else {
            break;
        }
    }
    float _e758 = final_crop_bottom_px;
    final_crop_bottom_px = (_e758 - 2.0);
    float _e760 = final_crop_left_px;
    float _e761 = final_crop_top_px;
    float _e762 = final_crop_right_px;
    float _e763 = final_crop_bottom_px;
    return clamp(vec4(_e760, _e761, _e762, _e763), vec4(0.0), vec4(512.0));
}

float HSM_GetSwappedScreenIndex_u0028_f1_u003b(inout float screen_index_5) {
    float out_index = 0.0;
    float _e582 = screen_index_5;
    out_index = _e582;
    float _e583 = HSM_DUALSCREEN_CORE_IMAGE_SWAP_SCREENS;
    if ((_e583 == 1.0)) {
        float _e585 = screen_index_5;
        if ((_e585 == 1.0)) {
            out_index = 2.0;
        } else {
            out_index = 1.0;
        }
    }
    float _e587 = out_index;
    return _e587;
}

void HSM_GetCroppedRotatedSizeAndPixelSampleAreaStart_u0028_f1_u003b_s21_u003b_vf2_u003b_vf2_u003b(inout float screen_index_6, highp sampler2D original_pass, inout vec2 cropped_rotated_size_1, inout vec2 cropped_sample_area_start) {
    float param_67 = 0.0;
    vec2 rotated_negative_crop_added_size = vec2(0.0);
    float default_crop_left_px = 0.0;
    float default_crop_top_px = 0.0;
    float default_crop_right_px = 0.0;
    float default_crop_bottom_px = 0.0;
    float zoom_crop_left_px = 0.0;
    float zoom_crop_top_px = 0.0;
    float zoom_crop_right_px = 0.0;
    float zoom_crop_bottom_px = 0.0;
    float crop_left_px_1 = 0.0;
    float crop_top_px_1 = 0.0;
    float crop_right_px_1 = 0.0;
    float crop_bottom_px_1 = 0.0;
    float final_crop_left_px_1 = 0.0;
    float final_crop_top_px_1 = 0.0;
    float final_crop_right_px_1 = 0.0;
    float final_crop_bottom_px_1 = 0.0;
    float zoom_crop = 0.0;
    vec2 base_cropped_size = vec2(0.0);
    vec4 max_crop_1 = vec4(0.0);
    vec2 black_sample_start_coord_px = vec2(0.0);
    vec2 black_sample_window = vec2(0.0);
    vec4 cropping = vec4(0.0);
    vec2 param_68 = vec2(0.0);
    vec2 param_69 = vec2(0.0);
    float param_70 = 0.0;
    vec4 param_71 = vec4(0.0);
    float _e613 = screen_index_6;
    param_67 = _e613;
    float _e614 = HSM_GetSwappedScreenIndex_u0028_f1_u003b(param_67);
    screen_index_6 = _e614;
    vec2 _e615 = HSM_GetRotatedDerezedSize_u0028_();
    rotated_negative_crop_added_size = _e615;
    float _e616 = MAX_NEGATIVE_CROP;
    float _e618 = rotated_negative_crop_added_size[0u];
    default_crop_left_px = floor((_e616 * _e618));
    float _e621 = MAX_NEGATIVE_CROP;
    float _e623 = rotated_negative_crop_added_size[1u];
    default_crop_top_px = floor((_e621 * _e623));
    float _e626 = MAX_NEGATIVE_CROP;
    float _e628 = rotated_negative_crop_added_size[0u];
    default_crop_right_px = floor((_e626 * _e628));
    float _e631 = MAX_NEGATIVE_CROP;
    float _e633 = rotated_negative_crop_added_size[1u];
    default_crop_bottom_px = floor((_e631 * _e633));
    float _e636 = HSM_CROP_PERCENT_ZOOM;
    float _e638 = rotated_negative_crop_added_size[0u];
    zoom_crop_left_px = floor((_e636 * _e638));
    float _e641 = HSM_CROP_PERCENT_ZOOM;
    float _e643 = rotated_negative_crop_added_size[1u];
    zoom_crop_top_px = floor((_e641 * _e643));
    float _e646 = HSM_CROP_PERCENT_ZOOM;
    float _e648 = rotated_negative_crop_added_size[0u];
    zoom_crop_right_px = floor((_e646 * _e648));
    float _e651 = HSM_CROP_PERCENT_ZOOM;
    float _e653 = rotated_negative_crop_added_size[1u];
    zoom_crop_bottom_px = floor((_e651 * _e653));
    float _e656 = HSM_CROP_PERCENT_LEFT;
    float _e658 = rotated_negative_crop_added_size[0u];
    crop_left_px_1 = floor((_e656 * _e658));
    float _e661 = HSM_CROP_PERCENT_TOP;
    float _e663 = rotated_negative_crop_added_size[1u];
    crop_top_px_1 = floor((_e661 * _e663));
    float _e666 = HSM_CROP_PERCENT_RIGHT;
    float _e668 = rotated_negative_crop_added_size[0u];
    crop_right_px_1 = floor((_e666 * _e668));
    float _e671 = HSM_CROP_PERCENT_BOTTOM;
    float _e673 = rotated_negative_crop_added_size[1u];
    crop_bottom_px_1 = floor((_e671 * _e673));
    final_crop_left_px_1 = 0.0;
    final_crop_top_px_1 = 0.0;
    final_crop_right_px_1 = 0.0;
    final_crop_bottom_px_1 = 0.0;
    float _e676 = HSM_DUALSCREEN_MODE;
    if ((_e676 > 0.0)) {
        zoom_crop = 0.0;
        float _e678 = screen_index_6;
        if ((_e678 == 2.0)) {
            float _e680 = HSM_2ND_SCREEN_CROP_PERCENT_LEFT;
            float _e682 = rotated_negative_crop_added_size[0u];
            crop_left_px_1 = floor((_e680 * _e682));
            float _e685 = HSM_2ND_SCREEN_CROP_PERCENT_TOP;
            float _e687 = rotated_negative_crop_added_size[1u];
            crop_top_px_1 = floor((_e685 * _e687));
            float _e690 = HSM_2ND_SCREEN_CROP_PERCENT_RIGHT;
            float _e692 = rotated_negative_crop_added_size[0u];
            crop_right_px_1 = floor((_e690 * _e692));
            float _e695 = HSM_2ND_SCREEN_CROP_PERCENT_BOTTOM;
            float _e697 = rotated_negative_crop_added_size[1u];
            crop_bottom_px_1 = floor((_e695 * _e697));
            float _e700 = HSM_2ND_SCREEN_CROP_PERCENT_ZOOM;
            zoom_crop = _e700;
            float _e701 = HSM_GetCoreImageSplitDirection_u0028_();
            if ((_e701 == 1.0)) {
                float _e704 = rotated_negative_crop_added_size[1u];
                float _e705 = HSM_DUALSCREEN_CORE_IMAGE_SPLIT_OFFSET;
                default_crop_top_px = floor((_e704 * (0.5 - _e705)));
                float _e709 = crop_top_px_1;
                crop_top_px_1 = floor((_e709 / 2.0));
                float _e712 = crop_bottom_px_1;
                crop_bottom_px_1 = floor((_e712 / 2.0));
            } else {
                float _e716 = rotated_negative_crop_added_size[0u];
                float _e717 = HSM_DUALSCREEN_CORE_IMAGE_SPLIT_OFFSET;
                default_crop_left_px = floor((_e716 * (0.5 - _e717)));
                float _e721 = crop_left_px_1;
                crop_left_px_1 = floor((_e721 / 2.0));
                float _e724 = crop_right_px_1;
                crop_right_px_1 = floor((_e724 / 2.0));
            }
        } else {
            float _e727 = HSM_CROP_PERCENT_ZOOM;
            zoom_crop = _e727;
            float _e728 = HSM_GetCoreImageSplitDirection_u0028_();
            if ((_e728 == 1.0)) {
                float _e731 = rotated_negative_crop_added_size[1u];
                float _e732 = HSM_DUALSCREEN_CORE_IMAGE_SPLIT_OFFSET;
                default_crop_bottom_px = floor((_e731 * (0.5 + _e732)));
                float _e736 = crop_top_px_1;
                crop_top_px_1 = floor((_e736 / 2.0));
                float _e739 = crop_bottom_px_1;
                crop_bottom_px_1 = floor((_e739 / 2.0));
            } else {
                float _e743 = rotated_negative_crop_added_size[0u];
                float _e744 = HSM_DUALSCREEN_CORE_IMAGE_SPLIT_OFFSET;
                default_crop_right_px = floor((_e743 * (0.5 + _e744)));
                float _e748 = crop_left_px_1;
                crop_left_px_1 = floor((_e748 / 2.0));
                float _e751 = crop_right_px_1;
                crop_right_px_1 = floor((_e751 / 2.0));
            }
        }
        vec2 _e754 = rotated_negative_crop_added_size;
        float _e755 = final_crop_left_px_1;
        float _e756 = final_crop_right_px_1;
        float _e758 = final_crop_top_px_1;
        float _e759 = final_crop_bottom_px_1;
        base_cropped_size = (_e754 - vec2((_e755 + _e756), (_e758 + _e759)));
        float _e763 = HSM_GetCoreImageSplitDirection_u0028_();
        if ((_e763 == 1.0)) {
            float _e766 = base_cropped_size[0u];
            float _e767 = zoom_crop;
            zoom_crop_top_px = floor(((_e766 * _e767) / 2.0));
        } else {
            float _e772 = base_cropped_size[1u];
            float _e773 = zoom_crop;
            zoom_crop_left_px = floor(((_e772 * _e773) / 2.0));
        }
        float _e777 = zoom_crop_left_px;
        zoom_crop_right_px = _e777;
        float _e778 = zoom_crop_top_px;
        zoom_crop_bottom_px = _e778;
        float _e779 = default_crop_top_px;
        float _e780 = crop_top_px_1;
        float _e782 = zoom_crop_top_px;
        float _e784 = final_crop_top_px_1;
        final_crop_top_px_1 = (_e784 + ((_e779 + _e780) + _e782));
        float _e786 = default_crop_left_px;
        float _e787 = crop_left_px_1;
        float _e789 = zoom_crop_left_px;
        float _e791 = final_crop_left_px_1;
        final_crop_left_px_1 = (_e791 + ((_e786 + _e787) + _e789));
        float _e793 = default_crop_right_px;
        float _e794 = crop_right_px_1;
        float _e796 = zoom_crop_right_px;
        float _e798 = final_crop_right_px_1;
        final_crop_right_px_1 = (_e798 + ((_e793 + _e794) + _e796));
        float _e800 = default_crop_bottom_px;
        float _e801 = crop_bottom_px_1;
        float _e803 = zoom_crop_bottom_px;
        float _e805 = final_crop_bottom_px_1;
        final_crop_bottom_px_1 = (_e805 + ((_e800 + _e801) + _e803));
    } else {
        float _e807 = HSM_CROP_MODE;
        if ((_e807 == 0.0)) {
            float _e809 = default_crop_left_px;
            final_crop_left_px_1 = _e809;
            float _e810 = default_crop_top_px;
            final_crop_top_px_1 = _e810;
            float _e811 = default_crop_right_px;
            final_crop_right_px_1 = _e811;
            float _e812 = default_crop_bottom_px;
            final_crop_bottom_px_1 = _e812;
        } else {
            float _e813 = HSM_CROP_MODE;
            if ((_e813 == 1.0)) {
                float _e815 = default_crop_left_px;
                float _e816 = crop_left_px_1;
                float _e818 = zoom_crop_left_px;
                float _e820 = default_crop_top_px;
                float _e821 = crop_top_px_1;
                float _e823 = zoom_crop_top_px;
                float _e825 = default_crop_right_px;
                float _e826 = crop_right_px_1;
                float _e828 = zoom_crop_right_px;
                float _e830 = default_crop_bottom_px;
                float _e831 = crop_bottom_px_1;
                float _e833 = zoom_crop_bottom_px;
                max_crop_1 = vec4(((_e815 + _e816) + _e818), ((_e820 + _e821) + _e823), ((_e825 + _e826) + _e828), ((_e830 + _e831) + _e833));
                black_sample_start_coord_px = vec2(0.0, 0.0);
                vec2 _e836 = rotated_negative_crop_added_size;
                black_sample_window = _e836;
                vec2 _e837 = black_sample_start_coord_px;
                param_68 = _e837;
                vec2 _e838 = black_sample_window;
                param_69 = _e838;
                param_70 = 100.0;
                vec4 _e839 = max_crop_1;
                param_71 = _e839;
                vec4 _e840 = HSM_GetBlackOnlyCropInPixels_u0028_s21_u003b_vf2_u003b_vf2_u003b_f1_u003b_vf4_u003b(original_pass, param_68, param_69, param_70, param_71);
                cropping = _e840;
                float _e842 = cropping[0u];
                final_crop_left_px_1 = _e842;
                float _e844 = cropping[1u];
                final_crop_top_px_1 = _e844;
                float _e846 = cropping[2u];
                final_crop_right_px_1 = _e846;
                float _e848 = cropping[3u];
                final_crop_bottom_px_1 = _e848;
            } else {
                float _e849 = default_crop_top_px;
                float _e850 = crop_top_px_1;
                float _e852 = zoom_crop_top_px;
                final_crop_top_px_1 = ((_e849 + _e850) + _e852);
                float _e854 = default_crop_left_px;
                float _e855 = crop_left_px_1;
                float _e857 = zoom_crop_left_px;
                final_crop_left_px_1 = ((_e854 + _e855) + _e857);
                float _e859 = default_crop_bottom_px;
                float _e860 = crop_bottom_px_1;
                float _e862 = zoom_crop_bottom_px;
                final_crop_bottom_px_1 = ((_e859 + _e860) + _e862);
                float _e864 = default_crop_right_px;
                float _e865 = crop_right_px_1;
                float _e867 = zoom_crop_right_px;
                final_crop_right_px_1 = ((_e864 + _e865) + _e867);
            }
        }
    }
    float _e869 = final_crop_top_px_1;
    final_crop_top_px_1 = clamp(_e869, 0.0, 20000.0);
    float _e871 = final_crop_bottom_px_1;
    final_crop_bottom_px_1 = clamp(_e871, 0.0, 20000.0);
    float _e873 = final_crop_left_px_1;
    final_crop_left_px_1 = clamp(_e873, 0.0, 20000.0);
    float _e875 = final_crop_right_px_1;
    final_crop_right_px_1 = clamp(_e875, 0.0, 20000.0);
    vec2 _e877 = rotated_negative_crop_added_size;
    float _e878 = final_crop_left_px_1;
    float _e879 = final_crop_right_px_1;
    float _e881 = final_crop_top_px_1;
    float _e882 = final_crop_bottom_px_1;
    cropped_rotated_size_1 = (_e877 - vec2((_e878 + _e879), (_e881 + _e882)));
    float _e886 = final_crop_left_px_1;
    float _e887 = final_crop_top_px_1;
    cropped_sample_area_start = vec2(_e886, _e887);
    return;
}

vec2 HSM_GetRotatedScreenDerezedSize_u0028_() {
    vec2 pass_size = vec2(0.0);
    vec4 _e582 = _group_0_binding_0_fs.DerezedPassSize;
    pass_size = _e582.xy;
    float _e584 = HSM_DUALSCREEN_MODE;
    if ((_e584 > 0.0)) {
        float _e586 = HSM_GetCoreImageSplitDirection_u0028_();
        if ((_e586 == 1.0)) {
            float _e589 = pass_size[1u];
            pass_size[1u] = (_e589 * 0.5);
        } else {
            float _e593 = pass_size[0u];
            pass_size[0u] = (_e593 * 0.5);
        }
    }
    float _e596 = HSM_ROTATE_CORE_IMAGE;
    vec2 _e598 = pass_size;
    float _e601 = HSM_ROTATE_CORE_IMAGE;
    vec2 _e604 = pass_size;
    return ((_e598.yx * abs(_e596)) + (_e604 * (1.0 - abs(_e601))));
}

vec4 HSM_GetColorForScreenInfoCache_u0028_vf2_u003b_s21_u003b_s21_u003b_s21_u003b(inout vec2 viewport_coord, highp sampler2D feedback_pass, highp sampler2D original_pass_1, highp sampler2D screen_placement_image) {
    vec4 out_color_1 = vec4(0.0);
    float output_aspect_2 = 0.0;
    vec2 rotated_derezed_size = vec2(0.0);
    vec2 cropped_rotated_size_2 = vec2(0.0);
    vec2 cropped_sample_area_start_pixel_coord = vec2(0.0);
    float param_75 = 0.0;
    vec2 param_76 = vec2(0.0);
    vec2 param_77 = vec2(0.0);
    float screen_aspect_3 = 0.0;
    float param_78 = 0.0;
    vec2 param_79 = vec2(0.0);
    float use_vertical_scanlines = 0.0;
    float param_80 = 0.0;
    vec2 sampling_dir_mult = vec2(0.0);
    float param_81 = 0.0;
    vec2 cropped_rotated_size_with_res_mult = vec2(0.0);
    vec2 param_82 = vec2(0.0);
    vec2 param_83 = vec2(0.0);
    vec3 screen_pos_and_height = vec3(0.0);
    float param_84 = 0.0;
    vec2 screen_scale_5 = vec2(0.0);
    float param_85 = 0.0;
    float param_86 = 0.0;
    vec2 param_87 = vec2(0.0);
    vec2 screen_size_1 = vec2(0.0);
    vec2 param_88 = vec2(0.0);
    float tube_sinden_border_thickness = 0.0;
    float local_5 = 0.0;
    vec2 tube_diffuse_scale = vec2(0.0);
    vec2 param_89 = vec2(0.0);
    float param_90 = 0.0;
    vec2 param_91 = vec2(0.0);
    float tube_diffuse_aspect = 0.0;
    float local_6 = 0.0;
    vec2 tube_scale = vec2(0.0);
    vec2 param_92 = vec2(0.0);
    float param_93 = 0.0;
    vec2 param_94 = vec2(0.0);
    vec2 pos_offset_1 = vec2(0.0);
    vec2 param_95 = vec2(0.0);
    vec2 param_96 = vec2(0.0);
    float param_97 = 0.0;
    vec2 rotated_core_preppezd_size = vec2(0.0);
    float param_98 = 0.0;
    vec2 cropped_size_2nd_screen = vec2(0.0);
    vec2 sample_area_start_pixel_coord_2nd_screen = vec2(0.0);
    float param_99 = 0.0;
    vec2 param_100 = vec2(0.0);
    vec2 param_101 = vec2(0.0);
    float screen_aspect_2nd_screen = 0.0;
    float local_7 = 0.0;
    vec2 screen_scale_2nd_screen = vec2(0.0);
    vec2 param_102 = vec2(0.0);
    float param_103 = 0.0;
    vec2 screen_size_2nd_screen = vec2(0.0);
    vec2 param_104 = vec2(0.0);
    vec2 cropped_size_with_res_mult_2nd_screen = vec2(0.0);
    vec2 param_105 = vec2(0.0);
    vec2 param_106 = vec2(0.0);
    vec2 tube_diffuse_scale_2nd_screen = vec2(0.0);
    vec2 param_107 = vec2(0.0);
    float param_108 = 0.0;
    vec2 param_109 = vec2(0.0);
    vec2 tube_scale_2nd_screen = vec2(0.0);
    vec2 param_110 = vec2(0.0);
    float param_111 = 0.0;
    vec2 param_112 = vec2(0.0);
    float tube_aspect_2nd_screen = 0.0;
    vec2 pos_offset_2nd_screen = vec2(0.0);
    vec2 param_113 = vec2(0.0);
    vec2 param_114 = vec2(0.0);
    float param_115 = 0.0;
    vec4 sample_2d_range = vec4(0.0);
    float parameter_sum = 0.0;
    float param_116 = 0.0;
    float param_117 = 0.0;
    vec2 param_118 = vec2(0.0);
    vec4 param_119 = vec4(0.0);
    vec2 param_120 = vec2(0.0);
    float param_121 = 0.0;
    float param_122 = 0.0;
    vec2 param_123 = vec2(0.0);
    vec4 param_124 = vec4(0.0);
    float param_125 = 0.0;
    float param_126 = 0.0;
    vec2 param_127 = vec2(0.0);
    vec4 param_128 = vec4(0.0);
    float param_129 = 0.0;
    float param_130 = 0.0;
    vec2 param_131 = vec2(0.0);
    vec4 param_132 = vec4(0.0);
    float param_133 = 0.0;
    float param_134 = 0.0;
    vec2 param_135 = vec2(0.0);
    vec4 param_136 = vec4(0.0);
    float param_137 = 0.0;
    float param_138 = 0.0;
    vec2 param_139 = vec2(0.0);
    vec4 param_140 = vec4(0.0);
    float param_141 = 0.0;
    float param_142 = 0.0;
    vec2 param_143 = vec2(0.0);
    vec4 param_144 = vec4(0.0);
    float param_145 = 0.0;
    float param_146 = 0.0;
    vec2 param_147 = vec2(0.0);
    vec4 param_148 = vec4(0.0);
    float param_149 = 0.0;
    float param_150 = 0.0;
    vec2 param_151 = vec2(0.0);
    vec4 param_152 = vec4(0.0);
    float param_153 = 0.0;
    float param_154 = 0.0;
    vec2 param_155 = vec2(0.0);
    vec4 param_156 = vec4(0.0);
    float param_157 = 0.0;
    float param_158 = 0.0;
    vec2 param_159 = vec2(0.0);
    vec4 param_160 = vec4(0.0);
    float param_161 = 0.0;
    float param_162 = 0.0;
    vec2 param_163 = vec2(0.0);
    vec4 param_164 = vec4(0.0);
    float param_165 = 0.0;
    float param_166 = 0.0;
    vec2 param_167 = vec2(0.0);
    vec4 param_168 = vec4(0.0);
    vec2 sample_coord_1 = vec2(0.0);
    float param_169 = 0.0;
    float param_170 = 0.0;
    vec4 texture_sample = vec4(0.0);
    float last_frame = 0.0;
    float param_171 = 0.0;
    float param_172 = 0.0;
    vec2 param_173 = vec2(0.0);
    vec4 param_174 = vec4(0.0);
    float param_175 = 0.0;
    float param_176 = 0.0;
    vec2 param_177 = vec2(0.0);
    vec4 param_178 = vec4(0.0);
    float param_179 = 0.0;
    float param_180 = 0.0;
    vec2 param_181 = vec2(0.0);
    vec4 param_182 = vec4(0.0);
    vec2 sample_coord_2 = vec2(0.0);
    vec4 texture_sample_1 = vec4(0.0);
    float param_183 = 0.0;
    float param_184 = 0.0;
    float parameter_sum_feedback = 0.0;
    float res_mult_size_sum = 0.0;
    float param_185 = 0.0;
    float param_186 = 0.0;
    float res_mult_size_sum_feedback = 0.0;
    float res_mult_size2_sum = 0.0;
    float param_187 = 0.0;
    float param_188 = 0.0;
    float res_mult_size2_sum_feedback = 0.0;
    bool cache_changed = false;
    bool local_8 = false;
    float param_189 = 0.0;
    float param_190 = 0.0;
    vec2 param_191 = vec2(0.0);
    vec4 param_192 = vec4(0.0);
    bool phi_4299_ = false;
    float _e752 = _group_0_binding_0_fs.DerezedPassSize[1u];
    float _e755 = _group_0_binding_0_fs.DerezedPassSize[1u];
    NEGATIVE_CROP_EXPAND_MULTIPLIER = (_e752 / _e755);
    float _e757 = NEGATIVE_CROP_EXPAND_MULTIPLIER;
    MAX_NEGATIVE_CROP = ((1.0 - (1.0 / _e757)) / 2.0);
    out_color_1 = vec4(0.0, 0.0, 0.0, 0.0);
    float _e763 = _group_0_binding_0_fs.FinalViewportSize[0u];
    float _e766 = _group_0_binding_0_fs.FinalViewportSize[1u];
    output_aspect_2 = (_e763 / _e766);
    vec2 _e768 = HSM_GetRotatedScreenDerezedSize_u0028_();
    rotated_derezed_size = _e768;
    cropped_rotated_size_2 = vec2(100.0, 100.0);
    cropped_sample_area_start_pixel_coord = vec2(100.0, 100.0);
    param_75 = 1.0;
    vec2 _e769 = cropped_rotated_size_2;
    param_76 = _e769;
    vec2 _e770 = cropped_sample_area_start_pixel_coord;
    param_77 = _e770;
    HSM_GetCroppedRotatedSizeAndPixelSampleAreaStart_u0028_f1_u003b_s21_u003b_vf2_u003b_vf2_u003b(param_75, original_pass_1, param_76, param_77);
    vec2 _e771 = param_76;
    cropped_rotated_size_2 = _e771;
    vec2 _e772 = param_77;
    cropped_sample_area_start_pixel_coord = _e772;
    param_78 = 1.0;
    vec2 _e773 = cropped_rotated_size_2;
    param_79 = _e773;
    float _e774 = HSM_GetScreenAspect_u0028_f1_u003b_vf2_u003b(param_78, param_79);
    screen_aspect_3 = _e774;
    float _e775 = screen_aspect_3;
    param_80 = _e775;
    float _e776 = HSM_GetUseVerticalScanlines_u0028_f1_u003b(param_80);
    use_vertical_scanlines = _e776;
    float _e777 = use_vertical_scanlines;
    param_81 = _e777;
    vec2 _e778 = HSM_GetResMult_u0028_f1_u003b(param_81);
    sampling_dir_mult = _e778;
    vec2 _e779 = cropped_rotated_size_2;
    param_82 = _e779;
    vec2 _e780 = sampling_dir_mult;
    param_83 = _e780;
    vec2 _e781 = HSM_GetCroppedRotatedSizeWithResMult_u0028_vf2_u003b_vf2_u003b(param_82, param_83);
    cropped_rotated_size_with_res_mult = _e781;
    param_84 = 60.0;
    vec3 _e782 = HSM_GetScreenPlacementAndHeight_u0028_s21_u003b_f1_u003b(screen_placement_image, param_84);
    screen_pos_and_height = _e782;
    float _e783 = screen_aspect_3;
    param_85 = _e783;
    float _e785 = screen_pos_and_height[2u];
    param_86 = _e785;
    vec2 _e786 = cropped_rotated_size_2;
    param_87 = _e786;
    vec2 _e787 = HSM_GetScreenScale_u0028_f1_u003b_f1_u003b_vf2_u003b(param_85, param_86, param_87);
    screen_scale_5 = _e787;
    vec2 _e788 = screen_scale_5;
    param_88 = _e788;
    vec2 _e789 = GetScreenSizeWithZoom_u0028_vf2_u003b(param_88);
    screen_size_1 = _e789;
    float _e790 = HSM_SINDEN_BORDER_ON;
    float _e792 = HSM_SINDEN_BORDER_EMPTY_TUBE_COMPENSATION;
    if (((_e790 > 0.5) && (_e792 > 0.5))) {
        float _e795 = HSM_SINDEN_BORDER_THICKNESS;
        local_5 = ((0.6 * _e795) * 60.0);
    } else {
        local_5 = 0.0;
    }
    float _e798 = local_5;
    tube_sinden_border_thickness = _e798;
    float _e800 = _group_0_binding_0_fs.HSM_TUBE_EMPTY_THICKNESS;
    float _e804 = _group_0_binding_0_fs.HSM_TUBE_EMPTY_THICKNESS_X_SCALE;
    float _e807 = tube_sinden_border_thickness;
    float _e810 = _group_0_binding_0_fs.HSM_TUBE_EMPTY_THICKNESS;
    float _e813 = screen_aspect_3;
    float _e814 = tube_sinden_border_thickness;
    vec2 _e818 = screen_scale_5;
    param_89 = _e818;
    float _e820 = screen_pos_and_height[2u];
    param_90 = _e820;
    param_91 = vec2(((((0.7 * _e800) / 100.0) * (_e804 / 100.0)) + _e807), (((0.7 * _e810) / 100.0) + (_e813 * _e814)));
    vec2 _e821 = HSM_GetTubeScale_u0028_vf2_u003b_f1_u003b_vf2_u003b(param_89, param_90, param_91);
    tube_diffuse_scale = _e821;
    float _e823 = tube_diffuse_scale[0u];
    float _e825 = tube_diffuse_scale[1u];
    float _e827 = output_aspect_2;
    tube_diffuse_aspect = ((_e823 / _e825) * _e827);
    float _e830 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_FORCE_ASPECT;
    if ((_e830 > 0.0)) {
        float _e833 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_FORCE_ASPECT;
        if ((_e833 == 1.0)) {
            float _e835 = screen_aspect_3;
            tube_diffuse_aspect = _e835;
        }
        float _e837 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_FORCE_ASPECT;
        if ((_e837 == 2.0)) {
            float _e839 = screen_aspect_3;
            if ((_e839 > 1.0)) {
                float _e842 = _group_0_binding_0_fs.HSM_TUBE_EXPLICIT_ASPECT;
                local_6 = _e842;
            } else {
                float _e844 = _group_0_binding_0_fs.HSM_TUBE_EXPLICIT_ASPECT;
                local_6 = (1.0 / _e844);
            }
            float _e846 = local_6;
            tube_diffuse_aspect = _e846;
        }
        float _e848 = tube_diffuse_scale[1u];
        float _e849 = tube_diffuse_aspect;
        float _e851 = output_aspect_2;
        float _e854 = tube_diffuse_scale[1u];
        tube_diffuse_scale = vec2(((_e848 * _e849) / _e851), _e854);
    }
    float _e857 = _group_0_binding_0_fs.HSM_TUBE_BLACK_EDGE_THICKNESS;
    float _e861 = _group_0_binding_0_fs.HSM_TUBE_BLACK_EDGE_THICKNESS_X_SCALE;
    float _e865 = _group_0_binding_0_fs.HSM_TUBE_BLACK_EDGE_THICKNESS;
    vec2 _e869 = tube_diffuse_scale;
    param_92 = _e869;
    float _e871 = screen_pos_and_height[2u];
    param_93 = _e871;
    param_94 = vec2((((0.7 * _e857) / 100.0) * (_e861 / 100.0)), ((0.7 * _e865) / 100.0));
    vec2 _e872 = HSM_GetTubeScale_u0028_vf2_u003b_f1_u003b_vf2_u003b(param_92, param_93, param_94);
    tube_scale = _e872;
    vec3 _e873 = screen_pos_and_height;
    param_95 = _e873.xy;
    vec2 _e875 = screen_scale_5;
    param_96 = _e875;
    param_97 = 1.0;
    vec2 _e876 = HSM_GetScreenPositionOffset_u0028_vf2_u003b_vf2_u003b_f1_u003b(param_95, param_96, param_97);
    pos_offset_1 = _e876;
    param_98 = 1.0;
    vec2 _e877 = HSM_GetRotatedScreenCorePreppedSize_u0028_f1_u003b(param_98);
    rotated_core_preppezd_size = _e877;
    cropped_size_2nd_screen = vec2(100.0, 100.0);
    sample_area_start_pixel_coord_2nd_screen = vec2(100.0, 100.0);
    param_99 = 2.0;
    vec2 _e878 = cropped_size_2nd_screen;
    param_100 = _e878;
    vec2 _e879 = sample_area_start_pixel_coord_2nd_screen;
    param_101 = _e879;
    HSM_GetCroppedRotatedSizeAndPixelSampleAreaStart_u0028_f1_u003b_s21_u003b_vf2_u003b_vf2_u003b(param_99, original_pass_1, param_100, param_101);
    vec2 _e880 = param_100;
    cropped_size_2nd_screen = _e880;
    vec2 _e881 = param_101;
    sample_area_start_pixel_coord_2nd_screen = _e881;
    float _e882 = HSM_2ND_SCREEN_ASPECT_RATIO_MODE;
    if ((_e882 == 1.0)) {
        float _e885 = cropped_size_2nd_screen[0u];
        float _e887 = cropped_size_2nd_screen[1u];
        local_7 = (_e885 / _e887);
    } else {
        float _e889 = screen_aspect_3;
        local_7 = _e889;
    }
    float _e890 = local_7;
    screen_aspect_2nd_screen = _e890;
    vec2 _e891 = screen_scale_5;
    param_102 = _e891;
    float _e892 = screen_aspect_2nd_screen;
    param_103 = _e892;
    vec2 _e893 = HSM_GetScreenScaleFor2ndScreen_u0028_vf2_u003b_f1_u003b(param_102, param_103);
    screen_scale_2nd_screen = _e893;
    vec2 _e894 = screen_scale_2nd_screen;
    param_104 = _e894;
    vec2 _e895 = GetScreenSizeWithZoom_u0028_vf2_u003b(param_104);
    screen_size_2nd_screen = _e895;
    vec2 _e896 = cropped_size_2nd_screen;
    param_105 = _e896;
    vec2 _e897 = sampling_dir_mult;
    param_106 = _e897;
    vec2 _e898 = HSM_GetCroppedRotatedSizeWithResMult_u0028_vf2_u003b_vf2_u003b(param_105, param_106);
    cropped_size_with_res_mult_2nd_screen = _e898;
    float _e900 = _group_0_binding_0_fs.HSM_TUBE_EMPTY_THICKNESS;
    float _e904 = _group_0_binding_0_fs.HSM_TUBE_EMPTY_THICKNESS_X_SCALE;
    float _e908 = _group_0_binding_0_fs.HSM_TUBE_EMPTY_THICKNESS;
    vec2 _e912 = screen_scale_2nd_screen;
    param_107 = _e912;
    param_108 = 0.8296;
    param_109 = vec2((((0.7 * _e900) / 100.0) * (_e904 / 100.0)), ((0.7 * _e908) / 100.0));
    vec2 _e913 = HSM_GetTubeScale_u0028_vf2_u003b_f1_u003b_vf2_u003b(param_107, param_108, param_109);
    tube_diffuse_scale_2nd_screen = _e913;
    float _e915 = _group_0_binding_0_fs.HSM_TUBE_BLACK_EDGE_THICKNESS;
    float _e919 = _group_0_binding_0_fs.HSM_TUBE_BLACK_EDGE_THICKNESS_X_SCALE;
    float _e923 = _group_0_binding_0_fs.HSM_TUBE_BLACK_EDGE_THICKNESS;
    vec2 _e927 = tube_diffuse_scale_2nd_screen;
    param_110 = _e927;
    param_111 = 0.8296;
    param_112 = vec2((((0.7 * _e915) / 100.0) * (_e919 / 100.0)), ((0.7 * _e923) / 100.0));
    vec2 _e928 = HSM_GetTubeScale_u0028_vf2_u003b_f1_u003b_vf2_u003b(param_110, param_111, param_112);
    tube_scale_2nd_screen = _e928;
    float _e930 = tube_scale_2nd_screen[0u];
    float _e932 = tube_scale_2nd_screen[1u];
    float _e934 = output_aspect_2;
    tube_aspect_2nd_screen = ((_e930 / _e932) * _e934);
    param_113 = vec2(0.5, 0.5);
    vec2 _e936 = screen_scale_2nd_screen;
    param_114 = _e936;
    param_115 = 2.0;
    vec2 _e937 = HSM_GetScreenPositionOffset_u0028_vf2_u003b_vf2_u003b_f1_u003b(param_113, param_114, param_115);
    pos_offset_2nd_screen = _e937;
    sample_2d_range = vec4(0.0, 0.0, 0.0, 0.0);
    float _e938 = HSM_GetParameterSum_u0028_();
    parameter_sum = _e938;
    param_116 = 1.0;
    param_117 = 1.0;
    vec4 _e939 = HSM_GetCacheSampleRange_u0028_f1_u003b_f1_u003b(param_116, param_117);
    sample_2d_range = _e939;
    vec2 _e940 = viewport_coord;
    param_118 = _e940;
    vec4 _e941 = sample_2d_range;
    param_119 = _e941;
    int _e942 = HSM_IsCoordIn2DRange_u0028_vf2_u003b_vf4_u003b(param_118, param_119);
    if ((_e942 == 1)) {
        vec2 _e944 = sampling_dir_mult;
        out_color_1[0u] = _e944.x;
        out_color_1[1u] = _e944.y;
        vec4 _e950 = _group_0_binding_0_fs.DerezedPassSize;
        param_120 = _e950.xy;
        float _e952 = HSM_GetAverageLuma_u0028_s21_u003b_vf2_u003b(original_pass_1, param_120);
        out_color_1[3u] = _e952;
    }
    param_121 = 2.0;
    param_122 = 1.0;
    vec4 _e954 = HSM_GetCacheSampleRange_u0028_f1_u003b_f1_u003b(param_121, param_122);
    sample_2d_range = _e954;
    vec2 _e955 = viewport_coord;
    param_123 = _e955;
    vec4 _e956 = sample_2d_range;
    param_124 = _e956;
    int _e957 = HSM_IsCoordIn2DRange_u0028_vf2_u003b_vf4_u003b(param_123, param_124);
    if ((_e957 == 1)) {
        float _e959 = screen_aspect_3;
        out_color_1[0u] = _e959;
        vec2 _e961 = screen_scale_5;
        out_color_1[2u] = _e961.x;
        out_color_1[3u] = _e961.y;
    }
    param_125 = 3.0;
    param_126 = 1.0;
    vec4 _e966 = HSM_GetCacheSampleRange_u0028_f1_u003b_f1_u003b(param_125, param_126);
    sample_2d_range = _e966;
    vec2 _e967 = viewport_coord;
    param_127 = _e967;
    vec4 _e968 = sample_2d_range;
    param_128 = _e968;
    int _e969 = HSM_IsCoordIn2DRange_u0028_vf2_u003b_vf4_u003b(param_127, param_128);
    if ((_e969 == 1)) {
        vec2 _e971 = tube_scale;
        out_color_1[0u] = _e971.x;
        out_color_1[1u] = _e971.y;
        vec2 _e976 = pos_offset_1;
        out_color_1[2u] = _e976.x;
        out_color_1[3u] = _e976.y;
    }
    param_129 = 4.0;
    param_130 = 1.0;
    vec4 _e981 = HSM_GetCacheSampleRange_u0028_f1_u003b_f1_u003b(param_129, param_130);
    sample_2d_range = _e981;
    vec2 _e982 = viewport_coord;
    param_131 = _e982;
    vec4 _e983 = sample_2d_range;
    param_132 = _e983;
    int _e984 = HSM_IsCoordIn2DRange_u0028_vf2_u003b_vf4_u003b(param_131, param_132);
    if ((_e984 == 1)) {
        vec2 _e986 = cropped_rotated_size_with_res_mult;
        out_color_1[0u] = _e986.x;
        out_color_1[1u] = _e986.y;
        vec2 _e991 = HSM_GetRotatedDerezedSize_u0028_();
        out_color_1[2u] = _e991.x;
        out_color_1[3u] = _e991.y;
    }
    param_133 = 1.0;
    param_134 = 2.0;
    vec4 _e996 = HSM_GetCacheSampleRange_u0028_f1_u003b_f1_u003b(param_133, param_134);
    sample_2d_range = _e996;
    vec2 _e997 = viewport_coord;
    param_135 = _e997;
    vec4 _e998 = sample_2d_range;
    param_136 = _e998;
    int _e999 = HSM_IsCoordIn2DRange_u0028_vf2_u003b_vf4_u003b(param_135, param_136);
    if ((_e999 == 1)) {
        vec2 _e1001 = cropped_rotated_size_2;
        out_color_1[0u] = _e1001.x;
        out_color_1[1u] = _e1001.y;
        vec2 _e1006 = cropped_sample_area_start_pixel_coord;
        out_color_1[2u] = _e1006.x;
        out_color_1[3u] = _e1006.y;
    }
    param_137 = 2.0;
    param_138 = 2.0;
    vec4 _e1011 = HSM_GetCacheSampleRange_u0028_f1_u003b_f1_u003b(param_137, param_138);
    sample_2d_range = _e1011;
    vec2 _e1012 = viewport_coord;
    param_139 = _e1012;
    vec4 _e1013 = sample_2d_range;
    param_140 = _e1013;
    int _e1014 = HSM_IsCoordIn2DRange_u0028_vf2_u003b_vf4_u003b(param_139, param_140);
    if ((_e1014 == 1)) {
        float _e1016 = screen_aspect_2nd_screen;
        out_color_1[0u] = _e1016;
        vec2 _e1018 = screen_scale_2nd_screen;
        out_color_1[1u] = _e1018.x;
        out_color_1[2u] = _e1018.y;
    }
    param_141 = 3.0;
    param_142 = 2.0;
    vec4 _e1023 = HSM_GetCacheSampleRange_u0028_f1_u003b_f1_u003b(param_141, param_142);
    sample_2d_range = _e1023;
    vec2 _e1024 = viewport_coord;
    param_143 = _e1024;
    vec4 _e1025 = sample_2d_range;
    param_144 = _e1025;
    int _e1026 = HSM_IsCoordIn2DRange_u0028_vf2_u003b_vf4_u003b(param_143, param_144);
    if ((_e1026 == 1)) {
        vec2 _e1028 = tube_scale_2nd_screen;
        out_color_1[0u] = _e1028.x;
        out_color_1[1u] = _e1028.y;
        vec2 _e1033 = pos_offset_2nd_screen;
        out_color_1[2u] = _e1033.x;
        out_color_1[3u] = _e1033.y;
    }
    param_145 = 4.0;
    param_146 = 2.0;
    vec4 _e1038 = HSM_GetCacheSampleRange_u0028_f1_u003b_f1_u003b(param_145, param_146);
    sample_2d_range = _e1038;
    vec2 _e1039 = viewport_coord;
    param_147 = _e1039;
    vec4 _e1040 = sample_2d_range;
    param_148 = _e1040;
    int _e1041 = HSM_IsCoordIn2DRange_u0028_vf2_u003b_vf4_u003b(param_147, param_148);
    if ((_e1041 == 1)) {
        vec2 _e1043 = cropped_size_with_res_mult_2nd_screen;
        out_color_1[0u] = _e1043.x;
        out_color_1[1u] = _e1043.y;
    }
    param_149 = 1.0;
    param_150 = 3.0;
    vec4 _e1048 = HSM_GetCacheSampleRange_u0028_f1_u003b_f1_u003b(param_149, param_150);
    sample_2d_range = _e1048;
    vec2 _e1049 = viewport_coord;
    param_151 = _e1049;
    vec4 _e1050 = sample_2d_range;
    param_152 = _e1050;
    int _e1051 = HSM_IsCoordIn2DRange_u0028_vf2_u003b_vf4_u003b(param_151, param_152);
    if ((_e1051 == 1)) {
        vec2 _e1053 = cropped_size_2nd_screen;
        out_color_1[0u] = _e1053.x;
        out_color_1[1u] = _e1053.y;
        vec2 _e1058 = sample_area_start_pixel_coord_2nd_screen;
        out_color_1[2u] = _e1058.x;
        out_color_1[3u] = _e1058.y;
    }
    param_153 = 2.0;
    param_154 = 3.0;
    vec4 _e1063 = HSM_GetCacheSampleRange_u0028_f1_u003b_f1_u003b(param_153, param_154);
    sample_2d_range = _e1063;
    vec2 _e1064 = viewport_coord;
    param_155 = _e1064;
    vec4 _e1065 = sample_2d_range;
    param_156 = _e1065;
    int _e1066 = HSM_IsCoordIn2DRange_u0028_vf2_u003b_vf4_u003b(param_155, param_156);
    if ((_e1066 == 1)) {
        vec4 _e1069 = _group_0_binding_0_fs.OriginalSize;
        vec2 _e1070 = _e1069.xy;
        out_color_1[0u] = _e1070.x;
        out_color_1[1u] = _e1070.y;
        vec2 _e1075 = HSM_GetRotatedCoreOriginalSize_u0028_();
        out_color_1[2u] = _e1075.x;
        out_color_1[3u] = _e1075.y;
    }
    param_157 = 3.0;
    param_158 = 3.0;
    vec4 _e1080 = HSM_GetCacheSampleRange_u0028_f1_u003b_f1_u003b(param_157, param_158);
    sample_2d_range = _e1080;
    vec2 _e1081 = viewport_coord;
    param_159 = _e1081;
    vec4 _e1082 = sample_2d_range;
    param_160 = _e1082;
    int _e1083 = HSM_IsCoordIn2DRange_u0028_vf2_u003b_vf4_u003b(param_159, param_160);
    if ((_e1083 == 1)) {
        float _e1085 = HSM_VIEWPORT_ZOOM;
        vec2 _e1086 = vec2(_e1085);
        out_color_1[0u] = _e1086.x;
        out_color_1[1u] = _e1086.y;
        float _e1091 = HSM_VIEWPORT_POSITION_X;
        float _e1092 = HSM_VIEWPORT_POSITION_Y;
        vec2 _e1093 = vec2(_e1091, _e1092);
        out_color_1[2u] = _e1093.x;
        out_color_1[3u] = _e1093.y;
    }
    param_161 = 4.0;
    param_162 = 3.0;
    vec4 _e1098 = HSM_GetCacheSampleRange_u0028_f1_u003b_f1_u003b(param_161, param_162);
    sample_2d_range = _e1098;
    vec2 _e1099 = viewport_coord;
    param_163 = _e1099;
    vec4 _e1100 = sample_2d_range;
    param_164 = _e1100;
    int _e1101 = HSM_IsCoordIn2DRange_u0028_vf2_u003b_vf4_u003b(param_163, param_164);
    if ((_e1101 == 1)) {
        vec2 _e1103 = screen_scale_2nd_screen;
        out_color_1[0u] = _e1103.x;
        out_color_1[1u] = _e1103.y;
        vec2 _e1108 = pos_offset_2nd_screen;
        out_color_1[2u] = _e1108.x;
        out_color_1[3u] = _e1108.y;
    }
    param_165 = 1.0;
    param_166 = 4.0;
    vec4 _e1113 = HSM_GetCacheSampleRange_u0028_f1_u003b_f1_u003b(param_165, param_166);
    sample_2d_range = _e1113;
    vec2 _e1114 = viewport_coord;
    param_167 = _e1114;
    vec4 _e1115 = sample_2d_range;
    param_168 = _e1115;
    int _e1116 = HSM_IsCoordIn2DRange_u0028_vf2_u003b_vf4_u003b(param_167, param_168);
    if ((_e1116 == 1)) {
        float _e1118 = parameter_sum;
        out_color_1[0u] = _e1118;
        param_169 = 1.0;
        param_170 = 4.0;
        vec2 _e1120 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_169, param_170);
        sample_coord_1 = _e1120;
        vec2 _e1121 = sample_coord_1;
        vec4 _e1122 = texture(feedback_pass, vec2(_e1121));
        texture_sample = _e1122;
        float _e1124 = texture_sample[1u];
        last_frame = floor(_e1124);
        float _e1126 = last_frame;
        int _e1128 = _group_0_binding_0_fs.FrameDirection;
        out_color_1[1u] = (_e1126 + float((_e1128 * 1)));
        vec2 _e1133 = rotated_derezed_size;
        out_color_1[2u] = _e1133.x;
        out_color_1[3u] = _e1133.y;
    }
    param_171 = 2.0;
    param_172 = 4.0;
    vec4 _e1138 = HSM_GetCacheSampleRange_u0028_f1_u003b_f1_u003b(param_171, param_172);
    sample_2d_range = _e1138;
    vec2 _e1139 = viewport_coord;
    param_173 = _e1139;
    vec4 _e1140 = sample_2d_range;
    param_174 = _e1140;
    int _e1141 = HSM_IsCoordIn2DRange_u0028_vf2_u003b_vf4_u003b(param_173, param_174);
    if ((_e1141 == 1)) {
        float _e1143 = NEGATIVE_CROP_EXPAND_MULTIPLIER;
        out_color_1[0u] = _e1143;
        float _e1145 = MAX_NEGATIVE_CROP;
        out_color_1[1u] = _e1145;
        float _e1147 = use_vertical_scanlines;
        out_color_1[2u] = _e1147;
    }
    param_175 = 3.0;
    param_176 = 4.0;
    vec4 _e1149 = HSM_GetCacheSampleRange_u0028_f1_u003b_f1_u003b(param_175, param_176);
    sample_2d_range = _e1149;
    vec2 _e1150 = viewport_coord;
    param_177 = _e1150;
    vec4 _e1151 = sample_2d_range;
    param_178 = _e1151;
    int _e1152 = HSM_IsCoordIn2DRange_u0028_vf2_u003b_vf4_u003b(param_177, param_178);
    if ((_e1152 == 1)) {
        vec2 _e1154 = tube_diffuse_scale;
        out_color_1[0u] = _e1154.x;
        out_color_1[1u] = _e1154.y;
        vec2 _e1159 = tube_diffuse_scale_2nd_screen;
        out_color_1[2u] = _e1159.x;
        out_color_1[3u] = _e1159.y;
    }
    param_179 = 4.0;
    param_180 = 4.0;
    vec4 _e1164 = HSM_GetCacheSampleRange_u0028_f1_u003b_f1_u003b(param_179, param_180);
    sample_2d_range = _e1164;
    vec2 _e1165 = viewport_coord;
    param_181 = _e1165;
    vec4 _e1166 = sample_2d_range;
    param_182 = _e1166;
    int _e1167 = HSM_IsCoordIn2DRange_u0028_vf2_u003b_vf4_u003b(param_181, param_182);
    if ((_e1167 == 1)) {
        vec2 _e1169 = screen_size_1;
        out_color_1[0u] = _e1169.x;
        out_color_1[1u] = _e1169.y;
        vec2 _e1174 = screen_size_2nd_screen;
        out_color_1[2u] = _e1174.x;
        out_color_1[3u] = _e1174.y;
    }
    sample_coord_2 = vec2(0.0, 0.0);
    texture_sample_1 = vec4(0.0, 0.0, 0.0, 0.0);
    param_183 = 1.0;
    param_184 = 4.0;
    vec2 _e1179 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_183, param_184);
    sample_coord_2 = _e1179;
    vec2 _e1180 = sample_coord_2;
    vec4 _e1181 = texture(feedback_pass, vec2(_e1180));
    texture_sample_1 = _e1181;
    float _e1183 = texture_sample_1[0u];
    parameter_sum_feedback = _e1183;
    float _e1185 = cropped_rotated_size_with_res_mult[0u];
    float _e1187 = cropped_rotated_size_with_res_mult[1u];
    res_mult_size_sum = (_e1185 + _e1187);
    param_185 = 4.0;
    param_186 = 1.0;
    vec2 _e1189 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_185, param_186);
    sample_coord_2 = _e1189;
    vec2 _e1190 = sample_coord_2;
    vec4 _e1191 = texture(feedback_pass, vec2(_e1190));
    texture_sample_1 = _e1191;
    vec4 _e1192 = texture_sample_1;
    CROPPED_ROTATED_SIZE_WITH_RES_MULT_FEEDBACK = _e1192.xy;
    float _e1195 = CROPPED_ROTATED_SIZE_WITH_RES_MULT_FEEDBACK[0u];
    float _e1197 = CROPPED_ROTATED_SIZE_WITH_RES_MULT_FEEDBACK[1u];
    res_mult_size_sum_feedback = (_e1195 + _e1197);
    float _e1200 = cropped_size_with_res_mult_2nd_screen[0u];
    float _e1202 = cropped_size_with_res_mult_2nd_screen[1u];
    res_mult_size2_sum = (_e1200 + _e1202);
    param_187 = 4.0;
    param_188 = 2.0;
    vec2 _e1204 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_187, param_188);
    sample_coord_2 = _e1204;
    vec2 _e1205 = sample_coord_2;
    vec4 _e1206 = texture(feedback_pass, vec2(_e1205));
    texture_sample_1 = _e1206;
    vec4 _e1207 = texture_sample_1;
    CROPPED_ROTATED_SIZE_WITH_RES_MULT_FEEDBACK = _e1207.xy;
    float _e1210 = CROPPED_ROTATED_SIZE_WITH_RES_MULT_FEEDBACK[0u];
    float _e1212 = CROPPED_ROTATED_SIZE_WITH_RES_MULT_FEEDBACK[1u];
    res_mult_size2_sum_feedback = (_e1210 + _e1212);
    float _e1214 = res_mult_size_sum;
    float _e1215 = res_mult_size_sum_feedback;
    float _e1217 = res_mult_size2_sum;
    float _e1218 = res_mult_size2_sum_feedback;
    bool _e1220 = ((_e1214 != _e1215) || (_e1217 != _e1218));
    phi_4299_ = _e1220;
    if (!(_e1220)) {
        float _e1222 = parameter_sum;
        float _e1223 = parameter_sum_feedback;
        phi_4299_ = (abs((_e1222 - _e1223)) > 1e-7);
    }
    bool _e1228 = phi_4299_;
    if (_e1228) {
        local_8 = true;
    } else {
        float _e1229 = HSM_CACHE_GRAPHICS_ON;
        local_8 = (false || (_e1229 < 0.5));
    }
    bool _e1232 = local_8;
    cache_changed = _e1232;
    param_189 = 8.0;
    param_190 = 8.0;
    vec4 _e1233 = HSM_GetCacheSampleRange_u0028_f1_u003b_f1_u003b(param_189, param_190);
    sample_2d_range = _e1233;
    vec2 _e1234 = viewport_coord;
    param_191 = _e1234;
    vec4 _e1235 = sample_2d_range;
    param_192 = _e1235;
    int _e1236 = HSM_IsCoordIn2DRange_u0028_vf2_u003b_vf4_u003b(param_191, param_192);
    if ((_e1236 == 1)) {
        bool _e1238 = cache_changed;
        out_color_1[0u] = float((_e1238 ? 1 : 0));
    }
    vec4 _e1242 = out_color_1;
    return _e1242;
}

void main_1() {
    float local_9 = 0.0;
    vec2 param_193 = vec2(0.0);
    FOLLOW_MODE_SCALE_AND_POS = 0.0;
    FOLLOW_MODE_EXACT = 1.0;
    NEGATIVE_CROP_EXPAND_MULTIPLIER = 0.5;
    MAX_NEGATIVE_CROP = 0.5;
    DEFAULT_SCREEN_ASPECT = 1.3329918;
    DEFAULT_BEZEL_ASPECT = 1.3227223;
    DEFAULT_SCREEN_SCALE = vec2(0.0, 0.0);
    DEFAULT_BEZEL_SCALE = vec2(0.0, 0.0);
    INFOCACHE_MAX_INDEX = 4;
    CACHE_INFO_CHANGED = false;
    CURRENT_FRAME_FROM_CACHE_INFO = 0.0;
    TUBE_DIFFUSE_MASK = 0.0;
    TUBE_MASK = 0.0;
    BEZEL_MASK = 0.0;
    INSIDE_BEZEL_MASK = 0.0;
    OUTSIDE_TUBE_MASK_FOR_IMAGE = 0.0;
    FRAME_MASK = 0.0;
    FRAME_MASK_FOR_IMAGE = 0.0;
    OUTSIDE_BEZEL_MASK = 0.0;
    OUTSIDE_FRAME_MASK_FOR_IMAGE = 0.0;
    OUTSIDE_FRAME_MASK = 0.0;
    CUTOUT_MASK = 0.0;
    SCREEN_INDEX = 1.0;
    SCREEN_ASPECT = 1.0;
    SCREEN_SCALE = vec2(1.0, 1.0);
    SCREEN_SCALE_WITH_ZOOM = vec2(1.0, 1.0);
    SCREEN_POS_OFFSET = vec2(0.15, 0.15);
    SCREEN_SCALE_2ND_SCREEN = vec2(1.0, 1.0);
    SCREEN_POS_OFFSET_1ST_SCREEN = vec2(0.15, 0.15);
    SCREEN_POS_OFFSET_2ND_SCREEN = vec2(0.15, 0.15);
    VIEWPORT_SCALE = vec2(1.0, 1.0);
    VIEWPORT_POS = vec2(1.0, 1.0);
    TUBE_SCALE = vec2(1.0, 1.0);
    TUBE_DIFFUSE_SCALE = vec2(1.0, 1.0);
    TUBE_DIFFUSE_ASPECT = 1.0;
    TUBE_DIFFUSE_SCALE_1ST_SCREEN = vec2(1.0, 1.0);
    TUBE_DIFFUSE_SCALE_2ND_SCREEN = vec2(1.0, 1.0);
    FRAME_SCALE = vec2(1.0, 1.0);
    BEZEL_OUTSIDE_SCALE = vec2(0.5, 0.5);
    BACKGROUND_SCALE = vec2(0.5, 0.5);
    LED_SCALE = vec2(0.5, 0.5);
    DEVICE_SCALE = vec2(0.5, 0.5);
    DEVICELED_SCALE = vec2(0.5, 0.5);
    DECAL_SCALE = vec2(0.5, 0.5);
    CAB_GLASS_SCALE = vec2(0.5, 0.5);
    TOP_IMAGE_SCALE = vec2(0.5, 0.5);
    AVERAGE_LUMA = 0.0;
    USE_VERTICAL_SCANLINES = 0.0;
    SAMPLING_SCANLINE_DIR_MULT = 0.0;
    SAMPLING_OPPOSITE_DIR_MULT = 0.0;
    CORE_SIZE = vec2(1.0, 1.0);
    ROTATED_CORE_ORIGINAL_SIZE = vec2(1.0, 1.0);
    ROTATED_CORE_PREPPED_SIZE = vec2(1.0, 1.0);
    ROTATED_DEREZED_SIZE = vec2(1.0, 1.0);
    CROPPED_UNROTATED_SIZE = vec2(1.0, 1.0);
    CROPPED_UNROTATED_SIZE_WITH_RES_MULT = vec2(1.0, 1.0);
    CROPPED_ROTATED_SIZE = vec2(1.0, 1.0);
    CROPPED_ROTATED_SIZE_WITH_RES_MULT = vec2(1.0, 1.0);
    CROPPED_ROTATED_SIZE_WITH_RES_MULT_FEEDBACK = vec2(1.0, 1.0);
    SAMPLE_AREA_START_PIXEL_COORD = vec2(1.0, 1.0);
    SCREEN_SIZE = vec2(1.0, 1.0);
    VIEWPORT_UNSCALED_COORD = vec2(0.5, 0.5);
    SCREEN_COORD = vec2(0.5, 0.5);
    TUBE_COORD = vec2(0.5, 0.5);
    TUBE_DIFFUSE_COORD = vec2(0.5, 0.5);
    TUBE_DIFFUSE_COORD_MIXED_POS = vec2(0.5, 0.5);
    BEZEL_OUTSIDE_COORD = vec2(0.5, 0.5);
    BACKGROUND_COORD = vec2(0.5, 0.5);
    DEVICE_COORD = vec2(0.5, 0.5);
    DEVICELED_COORD = vec2(0.5, 0.5);
    LED_COORD = vec2(0.5, 0.5);
    DECAL_COORD = vec2(0.5, 0.5);
    CAB_GLASS_COORD = vec2(0.5, 0.5);
    TOP_IMAGE_COORD = vec2(0.5, 0.5);
    SCREEN_CURVED_COORD = vec2(0.5, 0.5);
    TUBE_CURVED_COORD = vec2(0.5, 0.5);
    TUBE_DIFFUSE_CURVED_COORD = vec2(0.5, 0.5);
    BEZEL_OUTSIDE_CURVED_COORD = vec2(0.5, 0.5);
    FRAME_OUTSIDE_CURVED_COORD = vec2(0.5, 0.5);
    BACKGROUND_CURVED_COORD = vec2(0.5, 0.5);
    LED_CURVED_COORD = vec2(0.5, 0.5);
    DEVICE_CURVED_COORD = vec2(0.5, 0.5);
    DEVICELED_CURVED_COORD = vec2(0.5, 0.5);
    DECAL_CURVED_COORD = vec2(0.5, 0.5);
    CAB_GLASS_CURVED_COORD = vec2(0.5, 0.5);
    TOP_IMAGE_CURVED_COORD = vec2(0.5, 0.5);
    float _e583 = _group_0_binding_0_fs.HSM_RESOLUTION_DEBUG_ON;
    HSM_RESOLUTION_DEBUG_ON = _e583;
    float _e585 = _group_0_binding_0_fs.HSM_GLOBAL_GRAPHICS_BRIGHTNESS;
    HSM_GLOBAL_GRAPHICS_BRIGHTNESS = (_e585 / 100.0);
    float _e588 = _group_0_binding_0_fs.HSM_STATIC_LAYERS_GAMMA;
    HSM_STATIC_LAYERS_GAMMA = _e588;
    float _e590 = _group_0_binding_0_fs.HSM_AMBIENT_LIGHTING_OPACITY;
    HSM_AMBIENT_LIGHTING_OPACITY = (_e590 / 100.0);
    float _e593 = _group_0_binding_0_fs.HSM_AMBIENT1_OPACITY;
    float _e596 = _group_0_binding_0_fs.HSM_AMBIENT_LIGHTING_OPACITY;
    HSM_AMBIENT1_OPACITY = (((_e593 / 100.0) * _e596) / 100.0);
    float _e600 = _group_0_binding_0_fs.HSM_AMBIENT2_OPACITY;
    float _e603 = _group_0_binding_0_fs.HSM_AMBIENT_LIGHTING_OPACITY;
    HSM_AMBIENT2_OPACITY = (((_e600 / 100.0) * _e603) / 100.0);
    float _e607 = _group_0_binding_0_fs.HSM_AMBIENT_LIGHTING_SWAP_IMAGE_MODE;
    HSM_AMBIENT_LIGHTING_SWAP_IMAGE_MODE = _e607;
    float _e609 = _group_0_binding_0_fs.HSM_SINDEN_BORDER_ON;
    HSM_SINDEN_BORDER_ON = _e609;
    float _e611 = _group_0_binding_0_fs.HSM_SINDEN_BORDER_BRIGHTNESS;
    HSM_SINDEN_BORDER_BRIGHTNESS = (_e611 / 100.0);
    float _e614 = _group_0_binding_0_fs.HSM_SINDEN_BORDER_THICKNESS;
    HSM_SINDEN_BORDER_THICKNESS = (_e614 / 100.0);
    float _e617 = _group_0_binding_0_fs.HSM_SINDEN_BORDER_EMPTY_TUBE_COMPENSATION;
    HSM_SINDEN_BORDER_EMPTY_TUBE_COMPENSATION = _e617;
    float _e619 = _group_0_binding_0_fs.HSM_VIEWPORT_ZOOM;
    HSM_VIEWPORT_ZOOM = (_e619 / 100.0);
    float _e622 = _group_0_binding_0_fs.HSM_VIEWPORT_ZOOM_MASK;
    HSM_VIEWPORT_ZOOM_MASK = _e622;
    float _e624 = _group_0_binding_0_fs.HSM_VIEWPORT_POSITION_X;
    HSM_VIEWPORT_POSITION_X = ((-1.0 * _e624) / 1000.0);
    float _e628 = _group_0_binding_0_fs.HSM_VIEWPORT_POSITION_Y;
    HSM_VIEWPORT_POSITION_Y = ((-1.0 * _e628) / 1000.0);
    float _e632 = _group_0_binding_0_fs.HSM_FLIP_VIEWPORT_VERTICAL;
    HSM_FLIP_VIEWPORT_VERTICAL = -(((_e632 * 2.0) - 1.0));
    float _e637 = _group_0_binding_0_fs.HSM_FLIP_VIEWPORT_HORIZONTAL;
    HSM_FLIP_VIEWPORT_HORIZONTAL = -(((_e637 * 2.0) - 1.0));
    float _e642 = _group_0_binding_0_fs.HSM_FLIP_CORE_VERTICAL;
    HSM_FLIP_CORE_VERTICAL = -(((_e642 * 2.0) - 1.0));
    float _e647 = _group_0_binding_0_fs.HSM_FLIP_CORE_HORIZONTAL;
    HSM_FLIP_CORE_HORIZONTAL = -(((_e647 * 2.0) - 1.0));
    float _e652 = _group_0_binding_0_fs.HSM_ROTATE_CORE_IMAGE;
    HSM_ROTATE_CORE_IMAGE = _e652;
    float _e654 = _group_0_binding_0_fs.HSM_ASPECT_RATIO_ORIENTATION;
    HSM_ASPECT_RATIO_ORIENTATION = _e654;
    float _e656 = _group_0_binding_0_fs.HSM_ASPECT_RATIO_MODE;
    HSM_ASPECT_RATIO_MODE = _e656;
    float _e658 = _group_0_binding_0_fs.HSM_ASPECT_RATIO_EXPLICIT;
    HSM_ASPECT_RATIO_EXPLICIT = _e658;
    float _e660 = _group_0_binding_0_fs.HSM_VERTICAL_PRESET;
    HSM_VERTICAL_PRESET = _e660;
    float _e662 = _group_0_binding_0_fs.HSM_INT_SCALE_MAX_HEIGHT;
    HSM_INT_SCALE_MAX_HEIGHT = (_e662 / 100.0);
    float _e665 = _group_0_binding_0_fs.HSM_NON_INTEGER_SCALE;
    HSM_NON_INTEGER_SCALE = (_e665 / 100.0);
    float _e668 = _group_0_binding_0_fs.HSM_USE_PHYSICAL_SIZE_FOR_NON_INTEGER;
    HSM_USE_PHYSICAL_SIZE_FOR_NON_INTEGER = _e668;
    float _e670 = _group_0_binding_0_fs.HSM_PHYSICAL_MONITOR_ASPECT_RATIO;
    HSM_PHYSICAL_MONITOR_ASPECT_RATIO = _e670;
    float _e672 = _group_0_binding_0_fs.HSM_PHYSICAL_MONITOR_DIAGONAL_SIZE;
    HSM_PHYSICAL_MONITOR_DIAGONAL_SIZE = _e672;
    float _e674 = _group_0_binding_0_fs.HSM_PHYSICAL_SIM_TUBE_DIAGONAL_SIZE;
    HSM_PHYSICAL_SIM_TUBE_DIAGONAL_SIZE = _e674;
    float _e676 = _group_0_binding_0_fs.HSM_USE_IMAGE_FOR_PLACEMENT;
    HSM_USE_IMAGE_FOR_PLACEMENT = _e676;
    float _e678 = _group_0_binding_0_fs.HSM_PLACEMENT_IMAGE_USE_HORIZONTAL;
    HSM_PLACEMENT_IMAGE_USE_HORIZONTAL = _e678;
    float _e680 = _group_0_binding_0_fs.HSM_PLACEMENT_IMAGE_MODE;
    HSM_PLACEMENT_IMAGE_MODE = _e680;
    float _e682 = _group_0_binding_0_fs.HSM_NON_INTEGER_SCALE_OFFSET;
    HSM_NON_INTEGER_SCALE_OFFSET = (_e682 / 100.0);
    float _e685 = _group_0_binding_0_fs.HSM_USE_SNAP_TO_CLOSEST_INT_SCALE;
    HSM_USE_SNAP_TO_CLOSEST_INT_SCALE = _e685;
    float _e686 = HSM_USE_SNAP_TO_CLOSEST_INT_SCALE;
    if ((_e686 > 0.5)) {
        float _e689 = _group_0_binding_0_fs.HSM_SNAP_TO_CLOSEST_INT_SCALE_TOLERANCE;
        local_9 = (_e689 / 100.0);
    } else {
        local_9 = 0.0;
    }
    float _e691 = local_9;
    HSM_SNAP_TO_CLOSEST_INT_SCALE_TOLERANCE = _e691;
    float _e693 = _group_0_binding_0_fs.HSM_SCREEN_POSITION_X;
    HSM_SCREEN_POSITION_X = (_e693 / 1000.0);
    float _e696 = _group_0_binding_0_fs.HSM_SCREEN_POSITION_Y;
    HSM_SCREEN_POSITION_Y = ((-1.0 * _e696) / 1000.0);
    float _e700 = _group_0_binding_0_fs.HSM_CROP_MODE;
    HSM_CROP_MODE = _e700;
    float _e702 = _group_0_binding_0_fs.HSM_CROP_PERCENT_ZOOM;
    HSM_CROP_PERCENT_ZOOM = (_e702 / 100.0);
    float _e705 = _group_0_binding_0_fs.HSM_CROP_PERCENT_TOP;
    HSM_CROP_PERCENT_TOP = (_e705 / 100.0);
    float _e708 = _group_0_binding_0_fs.HSM_CROP_PERCENT_BOTTOM;
    HSM_CROP_PERCENT_BOTTOM = (_e708 / 100.0);
    float _e711 = _group_0_binding_0_fs.HSM_CROP_PERCENT_LEFT;
    HSM_CROP_PERCENT_LEFT = (_e711 / 100.0);
    float _e714 = _group_0_binding_0_fs.HSM_CROP_PERCENT_RIGHT;
    HSM_CROP_PERCENT_RIGHT = (_e714 / 100.0);
    float _e717 = _group_0_binding_0_fs.HSM_CROP_BLACK_THRESHOLD;
    HSM_CROP_BLACK_THRESHOLD = (_e717 / 100.0);
    float _e720 = _group_0_binding_0_fs.HSM_CORE_RES_SAMPLING_MULT_SCANLINE_DIR;
    HSM_CORE_RES_SAMPLING_MULT_SCANLINE_DIR = (_e720 / 100.0);
    float _e723 = _group_0_binding_0_fs.HSM_DOWNSAMPLE_BLUR_SCANLINE_DIR;
    HSM_DOWNSAMPLE_BLUR_SCANLINE_DIR = (_e723 / 100.0);
    float _e726 = _group_0_binding_0_fs.HSM_CORE_RES_SAMPLING_MULT_OPPOSITE_DIR;
    HSM_CORE_RES_SAMPLING_MULT_OPPOSITE_DIR = (_e726 / 100.0);
    float _e729 = _group_0_binding_0_fs.HSM_DOWNSAMPLE_BLUR_OPPOSITE_DIR;
    HSM_DOWNSAMPLE_BLUR_OPPOSITE_DIR = (_e729 / 100.0);
    float _e732 = _group_0_binding_0_fs.HSM_SCANLINE_DIRECTION;
    HSM_SCANLINE_DIRECTION = _e732;
    HSM_USE_GEOM = 0.0;
    float _e734 = _group_0_binding_0_fs.HSM_CURVATURE_MODE;
    HSM_CURVATURE_MODE = _e734;
    float _e736 = _group_0_binding_0_fs.HSM_CURVATURE_3D_RADIUS;
    HSM_CURVATURE_3D_RADIUS = (_e736 / 100.0);
    float _e739 = _group_0_binding_0_fs.HSM_CURVATURE_3D_VIEW_DIST;
    HSM_CURVATURE_3D_VIEW_DIST = (_e739 / 100.0);
    float _e742 = _group_0_binding_0_fs.HSM_CURVATURE_3D_TILT_ANGLE_X;
    HSM_CURVATURE_3D_TILT_ANGLE_X = (_e742 / 100.0);
    float _e745 = _group_0_binding_0_fs.HSM_CURVATURE_3D_TILT_ANGLE_Y;
    HSM_CURVATURE_3D_TILT_ANGLE_Y = (_e745 / 100.0);
    float _e748 = _group_0_binding_0_fs.HSM_CRT_CURVATURE_SCALE;
    HSM_CRT_CURVATURE_SCALE = (_e748 / 100.0);
    float _e751 = _group_0_binding_0_fs.HSM_CACHE_GRAPHICS_ON;
    HSM_CACHE_GRAPHICS_ON = _e751;
    float _e753 = _group_0_binding_0_fs.HSM_CACHE_UPDATE_INDICATOR_MODE;
    HSM_CACHE_UPDATE_INDICATOR_MODE = _e753;
    float _e755 = _group_0_binding_0_fs.HSM_AB_COMPARE_SHOW_MODE;
    HSM_AB_COMPARE_SHOW_MODE = _e755;
    float _e757 = _group_0_binding_0_fs.HSM_AB_COMPARE_AREA;
    HSM_AB_COMPARE_AREA = _e757;
    float _e759 = _group_0_binding_0_fs.HSM_AB_COMPARE_SPLIT_POSITION;
    HSM_AB_COMPARE_SPLIT_POSITION = (_e759 / 100.0);
    float _e762 = _group_0_binding_0_fs.HSM_AB_COMPARE_FREEZE_CRT_TUBE;
    HSM_AB_COMPARE_FREEZE_CRT_TUBE = _e762;
    float _e764 = _group_0_binding_0_fs.HSM_AB_COMPARE_FREEZE_GRAPHICS;
    HSM_AB_COMPARE_FREEZE_GRAPHICS = _e764;
    float _e766 = _group_0_binding_0_fs.HSM_SHOW_PASS_INDEX;
    HSM_SHOW_PASS_INDEX = _e766;
    float _e768 = _group_0_binding_0_fs.HSM_SHOW_PASS_APPLY_SCREEN_COORD;
    HSM_SHOW_PASS_APPLY_SCREEN_COORD = _e768;
    float _e770 = _group_0_binding_0_fs.HSM_SHOW_PASS_ALPHA;
    HSM_SHOW_PASS_ALPHA = _e770;
    float _e772 = _group_0_binding_0_fs.HSM_SCREEN_VIGNETTE_DUALSCREEN_VIS_MODE;
    HSM_SCREEN_VIGNETTE_DUALSCREEN_VIS_MODE = _e772;
    float _e774 = _group_0_binding_0_fs.HSM_MONOCHROME_DUALSCREEN_VIS_MODE;
    HSM_MONOCHROME_DUALSCREEN_VIS_MODE = _e774;
    float _e776 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_MODE;
    HSM_TUBE_DIFFUSE_MODE = _e776;
    float _e778 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_AMOUNT;
    HSM_TUBE_DIFFUSE_IMAGE_AMOUNT = (_e778 / 100.0);
    float _e781 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_DUALSCREEN_VIS_MODE;
    HSM_TUBE_DIFFUSE_IMAGE_DUALSCREEN_VIS_MODE = _e781;
    float _e783 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_COLORIZE_ON;
    HSM_TUBE_DIFFUSE_IMAGE_COLORIZE_ON = _e783;
    float _e785 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_HUE;
    HSM_TUBE_DIFFUSE_IMAGE_HUE = (_e785 / 360.0);
    float _e788 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_SATURATION;
    HSM_TUBE_DIFFUSE_IMAGE_SATURATION = (_e788 / 100.0);
    float _e791 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_BRIGHTNESS;
    HSM_TUBE_DIFFUSE_IMAGE_BRIGHTNESS = (_e791 / 100.0);
    float _e794 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_GAMMA;
    HSM_TUBE_DIFFUSE_IMAGE_GAMMA = _e794;
    float _e796 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_AMBIENT_LIGHTING;
    HSM_TUBE_DIFFUSE_IMAGE_AMBIENT_LIGHTING = (_e796 / 100.0);
    float _e799 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_AMBIENT2_LIGHTING;
    HSM_TUBE_DIFFUSE_IMAGE_AMBIENT2_LIGHTING = (_e799 / 100.0);
    float _e802 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_SCALE;
    HSM_TUBE_DIFFUSE_IMAGE_SCALE = (_e802 / 100.0);
    float _e805 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_SCALE_X;
    HSM_TUBE_DIFFUSE_IMAGE_SCALE_X = (_e805 / 100.0);
    float _e808 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_ROTATION;
    HSM_TUBE_DIFFUSE_IMAGE_ROTATION = _e808;
    float _e810 = _group_0_binding_0_fs.HSM_TUBE_SHADOW_IMAGE_ON;
    HSM_TUBE_SHADOW_IMAGE_ON = _e810;
    float _e812 = _group_0_binding_0_fs.HSM_TUBE_SHADOW_IMAGE_OPACITY;
    HSM_TUBE_SHADOW_IMAGE_OPACITY = (_e812 / 100.0);
    float _e815 = _group_0_binding_0_fs.HSM_TUBE_SHADOW_IMAGE_POS_X;
    HSM_TUBE_SHADOW_IMAGE_POS_X = (_e815 / 100.0);
    float _e818 = _group_0_binding_0_fs.HSM_TUBE_SHADOW_IMAGE_POS_Y;
    HSM_TUBE_SHADOW_IMAGE_POS_Y = (_e818 / 100.0);
    float _e821 = _group_0_binding_0_fs.HSM_TUBE_SHADOW_IMAGE_SCALE_X;
    HSM_TUBE_SHADOW_IMAGE_SCALE_X = (_e821 / 100.0);
    float _e824 = _group_0_binding_0_fs.HSM_TUBE_SHADOW_IMAGE_SCALE_Y;
    HSM_TUBE_SHADOW_IMAGE_SCALE_Y = (_e824 / 100.0);
    float _e827 = _group_0_binding_0_fs.HSM_TUBE_SHADOW_CURVATURE_SCALE;
    HSM_TUBE_SHADOW_CURVATURE_SCALE = (_e827 / 100.0);
    float _e830 = _group_0_binding_0_fs.HSM_TUBE_STATIC_REFLECTION_IMAGE_ON;
    HSM_TUBE_STATIC_REFLECTION_IMAGE_ON = _e830;
    float _e832 = _group_0_binding_0_fs.HSM_TUBE_STATIC_REFLECTION_IMAGE_DUALSCREEN_VIS_MODE;
    HSM_TUBE_STATIC_REFLECTION_IMAGE_DUALSCREEN_VIS_MODE = _e832;
    float _e834 = _group_0_binding_0_fs.HSM_TUBE_STATIC_REFLECTION_IMAGE_OPACITY;
    HSM_TUBE_STATIC_REFLECTION_IMAGE_OPACITY = (_e834 / 100.0);
    float _e837 = _group_0_binding_0_fs.HSM_TUBE_STATIC_OPACITY_DIFFUSE_MULTIPLY;
    HSM_TUBE_STATIC_OPACITY_DIFFUSE_MULTIPLY = (_e837 / 100.0);
    float _e840 = _group_0_binding_0_fs.HSM_TUBE_STATIC_BLACK_LEVEL;
    HSM_TUBE_STATIC_BLACK_LEVEL = ((_e840 / 1000.0) + 1.0);
    float _e844 = _group_0_binding_0_fs.HSM_TUBE_STATIC_AMBIENT_LIGHTING;
    HSM_TUBE_STATIC_AMBIENT_LIGHTING = (_e844 / 100.0);
    float _e847 = _group_0_binding_0_fs.HSM_TUBE_STATIC_AMBIENT2_LIGHTING;
    HSM_TUBE_STATIC_AMBIENT2_LIGHTING = (_e847 / 100.0);
    float _e850 = _group_0_binding_0_fs.HSM_TUBE_STATIC_SCALE;
    HSM_TUBE_STATIC_SCALE = (_e850 / 100.0);
    float _e853 = _group_0_binding_0_fs.HSM_TUBE_STATIC_SCALE_X;
    HSM_TUBE_STATIC_SCALE_X = (_e853 / 100.0);
    float _e856 = _group_0_binding_0_fs.HSM_TUBE_STATIC_POS_X;
    HSM_TUBE_STATIC_POS_X = (_e856 / -1000.0);
    float _e859 = _group_0_binding_0_fs.HSM_TUBE_STATIC_POS_Y;
    HSM_TUBE_STATIC_POS_Y = (_e859 / 1000.0);
    float _e862 = _group_0_binding_0_fs.HSM_TUBE_STATIC_SHADOW_OPACITY;
    HSM_TUBE_STATIC_SHADOW_OPACITY = (_e862 / 100.0);
    float _e865 = _group_0_binding_0_fs.HSM_TUBE_STATIC_DITHER_SAMPLES;
    HSM_TUBE_STATIC_DITHER_SAMPLES = _e865;
    float _e867 = _group_0_binding_0_fs.HSM_TUBE_STATIC_DITHER_DISTANCE;
    HSM_TUBE_STATIC_DITHER_DISTANCE = _e867;
    float _e869 = _group_0_binding_0_fs.HSM_TUBE_STATIC_DITHER_AMOUNT;
    HSM_TUBE_STATIC_DITHER_AMOUNT = _e869;
    float _e871 = _group_0_binding_0_fs.HSM_TUBE_OPACITY;
    HSM_TUBE_OPACITY = (_e871 / 100.0);
    float _e874 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_ON;
    HSM_TUBE_COLORED_GEL_IMAGE_ON = _e874;
    float _e876 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_SCALE;
    HSM_TUBE_COLORED_GEL_IMAGE_SCALE = (_e876 / 100.0);
    float _e879 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_FLIP_HORIZONTAL;
    HSM_TUBE_COLORED_GEL_IMAGE_FLIP_HORIZONTAL = -(((_e879 * 2.0) - 1.0));
    float _e884 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_FLIP_VERTICAL;
    HSM_TUBE_COLORED_GEL_IMAGE_FLIP_VERTICAL = -(((_e884 * 2.0) - 1.0));
    float _e889 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_DUALSCREEN_VIS_MODE;
    HSM_TUBE_COLORED_GEL_IMAGE_DUALSCREEN_VIS_MODE = _e889;
    float _e891 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_MULTIPLY_AMOUNT;
    HSM_TUBE_COLORED_GEL_IMAGE_MULTIPLY_AMOUNT = (_e891 / 100.0);
    float _e894 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_ADDITIVE_AMOUNT;
    HSM_TUBE_COLORED_GEL_IMAGE_ADDITIVE_AMOUNT = (_e894 / 100.0);
    float _e897 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_NORMAL_AMOUNT;
    HSM_TUBE_COLORED_GEL_IMAGE_NORMAL_AMOUNT = (_e897 / 100.0);
    float _e900 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_TRANSPARENCY_THRESHOLD;
    HSM_TUBE_COLORED_GEL_IMAGE_TRANSPARENCY_THRESHOLD = (_e900 / 100.0);
    float _e903 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_NORMAL_BRIGHTNESS;
    HSM_TUBE_COLORED_GEL_IMAGE_NORMAL_BRIGHTNESS = (_e903 / 100.0);
    float _e906 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_NORMAL_VIGNETTE;
    HSM_TUBE_COLORED_GEL_IMAGE_NORMAL_VIGNETTE = (_e906 / 100.0);
    float _e909 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_FAKE_SCANLINE_AMOUNT;
    HSM_TUBE_COLORED_GEL_IMAGE_FAKE_SCANLINE_AMOUNT = (_e909 / 100.0);
    float _e912 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_AMBIENT_LIGHTING;
    HSM_TUBE_COLORED_GEL_IMAGE_AMBIENT_LIGHTING = (_e912 / 100.0);
    float _e915 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_AMBIENT2_LIGHTING;
    HSM_TUBE_COLORED_GEL_IMAGE_AMBIENT2_LIGHTING = (_e915 / 100.0);
    HSM_SHOW_CRT_ON_TOP_OF_COLORED_GEL = 0.0;
    float _e918 = _group_0_binding_0_fs.HSM_DUALSCREEN_MODE;
    HSM_DUALSCREEN_MODE = _e918;
    float _e920 = _group_0_binding_0_fs.HSM_DUALSCREEN_CORE_IMAGE_SPLIT_MODE;
    HSM_DUALSCREEN_CORE_IMAGE_SPLIT_MODE = _e920;
    float _e922 = _group_0_binding_0_fs.HSM_DUALSCREEN_CORE_IMAGE_SWAP_SCREENS;
    HSM_DUALSCREEN_CORE_IMAGE_SWAP_SCREENS = _e922;
    float _e924 = _group_0_binding_0_fs.HSM_DUALSCREEN_CORE_IMAGE_SPLIT_OFFSET;
    HSM_DUALSCREEN_CORE_IMAGE_SPLIT_OFFSET = (_e924 / 1000.0);
    float _e927 = _group_0_binding_0_fs.HSM_DUALSCREEN_VIEWPORT_SPLIT_LOCATION;
    HSM_DUALSCREEN_VIEWPORT_SPLIT_LOCATION = (_e927 / 1000.0);
    float _e930 = _group_0_binding_0_fs.HSM_DUALSCREEN_SHIFT_POSITION_WITH_SCALE;
    HSM_DUALSCREEN_SHIFT_POSITION_WITH_SCALE = _e930;
    float _e932 = _group_0_binding_0_fs.HSM_DUALSCREEN_POSITION_OFFSET_BETWEEN_SCREENS;
    HSM_DUALSCREEN_POSITION_OFFSET_BETWEEN_SCREENS = (_e932 / 1000.0);
    float _e935 = _group_0_binding_0_fs.HSM_2ND_SCREEN_ASPECT_RATIO_MODE;
    HSM_2ND_SCREEN_ASPECT_RATIO_MODE = _e935;
    float _e937 = _group_0_binding_0_fs.HSM_2ND_SCREEN_INDEPENDENT_SCALE;
    HSM_2ND_SCREEN_INDEPENDENT_SCALE = _e937;
    float _e939 = _group_0_binding_0_fs.HSM_2ND_SCREEN_SCALE_OFFSET;
    HSM_2ND_SCREEN_SCALE_OFFSET = (_e939 / 100.0);
    float _e942 = _group_0_binding_0_fs.HSM_2ND_SCREEN_POS_X;
    HSM_2ND_SCREEN_POS_X = (_e942 / 1000.0);
    float _e945 = _group_0_binding_0_fs.HSM_2ND_SCREEN_POS_Y;
    HSM_2ND_SCREEN_POS_Y = (_e945 / 1000.0);
    float _e948 = _group_0_binding_0_fs.HSM_2ND_SCREEN_CROP_PERCENT_ZOOM;
    HSM_2ND_SCREEN_CROP_PERCENT_ZOOM = (_e948 / 100.0);
    float _e951 = _group_0_binding_0_fs.HSM_2ND_SCREEN_CROP_PERCENT_TOP;
    HSM_2ND_SCREEN_CROP_PERCENT_TOP = (_e951 / 100.0);
    float _e954 = _group_0_binding_0_fs.HSM_2ND_SCREEN_CROP_PERCENT_BOTTOM;
    HSM_2ND_SCREEN_CROP_PERCENT_BOTTOM = (_e954 / 100.0);
    float _e957 = _group_0_binding_0_fs.HSM_2ND_SCREEN_CROP_PERCENT_LEFT;
    HSM_2ND_SCREEN_CROP_PERCENT_LEFT = (_e957 / 100.0);
    float _e960 = _group_0_binding_0_fs.HSM_2ND_SCREEN_CROP_PERCENT_RIGHT;
    HSM_2ND_SCREEN_CROP_PERCENT_RIGHT = (_e960 / 100.0);
    float _e963 = _group_0_binding_0_fs.HSM_SCREEN_REFLECTION_SCALE;
    HSM_SCREEN_REFLECTION_SCALE = (_e963 / 100.0);
    float _e966 = _group_0_binding_0_fs.HSM_SCREEN_REFLECTION_POS_X;
    HSM_SCREEN_REFLECTION_POS_X = (_e966 / 600.0);
    float _e969 = _group_0_binding_0_fs.HSM_SCREEN_REFLECTION_POS_Y;
    HSM_SCREEN_REFLECTION_POS_Y = (_e969 / 600.0);
    float _e972 = _group_0_binding_0_fs.HSM_AMBIENT1_HUE;
    HSM_AMBIENT1_HUE = (_e972 / 360.0);
    float _e975 = _group_0_binding_0_fs.HSM_AMBIENT1_SATURATION;
    HSM_AMBIENT1_SATURATION = (_e975 / 100.0);
    float _e978 = _group_0_binding_0_fs.HSM_AMBIENT1_VALUE;
    HSM_AMBIENT1_VALUE = (_e978 / 100.0);
    float _e981 = _group_0_binding_0_fs.HSM_AMBIENT1_CONTRAST;
    HSM_AMBIENT1_CONTRAST = (_e981 / 100.0);
    float _e984 = _group_0_binding_0_fs.HSM_AMBIENT1_SCALE_KEEP_ASPECT;
    HSM_AMBIENT1_SCALE_KEEP_ASPECT = _e984;
    float _e986 = _group_0_binding_0_fs.HSM_AMBIENT1_SCALE_INHERIT_MODE;
    HSM_AMBIENT1_SCALE_INHERIT_MODE = _e986;
    float _e988 = _group_0_binding_0_fs.HSM_AMBIENT1_SCALE;
    HSM_AMBIENT1_SCALE = (_e988 / 100.0);
    float _e991 = _group_0_binding_0_fs.HSM_AMBIENT1_SCALE_X;
    HSM_AMBIENT1_SCALE_X = (_e991 / 100.0);
    float _e994 = _group_0_binding_0_fs.HSM_AMBIENT1_ROTATE;
    HSM_AMBIENT1_ROTATE = _e994;
    float _e996 = _group_0_binding_0_fs.HSM_AMBIENT1_MIRROR_HORZ;
    HSM_AMBIENT1_MIRROR_HORZ = _e996;
    float _e998 = _group_0_binding_0_fs.HSM_AMBIENT1_POS_INHERIT_MODE;
    HSM_AMBIENT1_POS_INHERIT_MODE = _e998;
    float _e1000 = _group_0_binding_0_fs.HSM_AMBIENT1_POSITION_X;
    HSM_AMBIENT1_POSITION_X = (_e1000 / -1000.0);
    float _e1003 = _group_0_binding_0_fs.HSM_AMBIENT1_POSITION_Y;
    HSM_AMBIENT1_POSITION_Y = ((-1.0 * _e1003) / -1000.0);
    HSM_AMBIENT1_DITHERING_SAMPLES = 0.0;
    float _e1007 = _group_0_binding_0_fs.HSM_AMBIENT2_HUE;
    HSM_AMBIENT2_HUE = (_e1007 / 360.0);
    float _e1010 = _group_0_binding_0_fs.HSM_AMBIENT2_SATURATION;
    HSM_AMBIENT2_SATURATION = (_e1010 / 100.0);
    float _e1013 = _group_0_binding_0_fs.HSM_AMBIENT2_VALUE;
    HSM_AMBIENT2_VALUE = (_e1013 / 100.0);
    float _e1016 = _group_0_binding_0_fs.HSM_AMBIENT2_CONTRAST;
    HSM_AMBIENT2_CONTRAST = (_e1016 / 100.0);
    float _e1019 = _group_0_binding_0_fs.HSM_AMBIENT2_SCALE_KEEP_ASPECT;
    HSM_AMBIENT2_SCALE_KEEP_ASPECT = _e1019;
    float _e1021 = _group_0_binding_0_fs.HSM_AMBIENT2_SCALE_INHERIT_MODE;
    HSM_AMBIENT2_SCALE_INHERIT_MODE = _e1021;
    float _e1023 = _group_0_binding_0_fs.HSM_AMBIENT2_SCALE;
    HSM_AMBIENT2_SCALE = (_e1023 / 100.0);
    float _e1026 = _group_0_binding_0_fs.HSM_AMBIENT2_SCALE_X;
    HSM_AMBIENT2_SCALE_X = (_e1026 / 100.0);
    float _e1029 = _group_0_binding_0_fs.HSM_AMBIENT2_ROTATE;
    HSM_AMBIENT2_ROTATE = _e1029;
    float _e1031 = _group_0_binding_0_fs.HSM_AMBIENT2_MIRROR_HORZ;
    HSM_AMBIENT2_MIRROR_HORZ = _e1031;
    float _e1033 = _group_0_binding_0_fs.HSM_AMBIENT2_POS_INHERIT_MODE;
    HSM_AMBIENT2_POS_INHERIT_MODE = _e1033;
    float _e1035 = _group_0_binding_0_fs.HSM_AMBIENT2_POSITION_X;
    HSM_AMBIENT2_POSITION_X = (_e1035 / -1000.0);
    float _e1038 = _group_0_binding_0_fs.HSM_AMBIENT2_POSITION_Y;
    HSM_AMBIENT2_POSITION_Y = ((-1.0 * _e1038) / -1000.0);
    float _e1042 = _group_0_binding_0_fs.HSM_BZL_OPACITY;
    HSM_BZL_OPACITY = (_e1042 / 100.0);
    float _e1045 = _group_0_binding_0_fs.HSM_BZL_BLEND_MODE;
    HSM_BZL_BLEND_MODE = _e1045;
    float _e1047 = _group_0_binding_0_fs.HSM_BZL_WIDTH;
    HSM_BZL_WIDTH = (_e1047 * 0.0008624);
    float _e1050 = _group_0_binding_0_fs.HSM_BZL_HEIGHT;
    HSM_BZL_HEIGHT = (_e1050 * 0.0008732);
    float _e1053 = _group_0_binding_0_fs.HSM_BZL_INNER_CORNER_RADIUS_SCALE;
    HSM_BZL_INNER_CORNER_RADIUS_SCALE = (_e1053 / 100.0);
    float _e1056 = _group_0_binding_0_fs.HSM_CRT_SCREEN_BLEND_MODE;
    HSM_CRT_SCREEN_BLEND_MODE = _e1056;
    float _e1058 = _group_0_binding_0_fs.HSM_POTATO_SHOW_BG_OVER_SCREEN;
    HSM_POTATO_SHOW_BG_OVER_SCREEN = _e1058;
    float _e1060 = _group_0_binding_0_fs.HSM_BG_BLEND_MODE;
    HSM_BG_BLEND_MODE = _e1060;
    float _e1062 = _group_0_binding_0_fs.HSM_POTATO_COLORIZE_CRT_WITH_BG;
    HSM_POTATO_COLORIZE_CRT_WITH_BG = (_e1062 / 100.0);
    float _e1065 = _group_0_binding_0_fs.HSM_POTATO_COLORIZE_BRIGHTNESS;
    HSM_POTATO_COLORIZE_BRIGHTNESS = (_e1065 / 100.0);
    float _e1068 = _group_0_binding_0_fs.HSM_BG_OPACITY;
    HSM_BG_OPACITY = (_e1068 / 100.0);
    float _e1071 = _group_0_binding_0_fs.HSM_BG_BRIGHTNESS;
    HSM_BG_BRIGHTNESS = (_e1071 / 100.0);
    SOURCE_MATTE_PREMULTIPLIED = 0.0;
    SOURCE_MATTE_WHITE = 1.0;
    SOURCE_MATTE_NONE = 2.0;
    BLEND_MODE_OFF = 0.0;
    BLEND_MODE_NORMAL = 1.0;
    BLEND_MODE_ADD = 2.0;
    BLEND_MODE_MULTIPLY = 3.0;
    CURVATURE_MODE_OFF = 0.0;
    CURVATURE_MODE_2D = 1.0;
    CURVATURE_MODE_2D_CYLINDER = 2.0;
    CURVATURE_MODE_3D_1_ = 3.0;
    CURVATURE_MODE_3D_2_ = 4.0;
    CURVATURE_MODE_3D_CYLINDER = 5.0;
    vec2 _e1073 = vTexCoord_1;
    param_193 = _e1073;
    vec4 _e1074 = HSM_GetColorForScreenInfoCache_u0028_vf2_u003b_s21_u003b_s21_u003b_s21_u003b(param_193, _group_0_binding_2_fs, _group_0_binding_1_fs, _group_0_binding_3_fs);
    FragColor = _e1074;
    return;
}

void main() {
    vec2 vTexCoord = _vs2fs_location0;
    vTexCoord_1 = vTexCoord;
    main_1();
    vec4 _e3 = FragColor;
    _fs2p_location0 = _e3;
    return;
}

// Baked by tools/potato-bake (lot POTATO-GL): do not edit.
