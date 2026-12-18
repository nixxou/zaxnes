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

vec2 vTexCoord_2 = vec2(0.0);

uniform highp sampler2D _group_0_binding_6_fs;

vec4 FragColor = vec4(0.0);

uniform highp sampler2D _group_0_binding_2_fs;

uniform highp sampler2D _group_0_binding_3_fs;

smooth in vec2 _vs2fs_location0;
layout(location = 0) out vec4 _fs2p_location0;

float HSM_GetCornerMask_u0028_vf2_u003b_f1_u003b_f1_u003b_f1_u003b(inout vec2 in_coord, inout float screen_aspect, inout float corner_radius, inout float edge_sharpness) {
    vec2 new_coord = vec2(0.0);
    vec2 corner_distance = vec2(0.0);
    float distance_ = 0.0;
    vec2 _e603 = in_coord;
    vec2 _e604 = in_coord;
    float _e607 = screen_aspect;
    new_coord = (min(_e603, (vec2(1.0, 1.0) - _e604)) * vec2(_e607, 1.0));
    float _e610 = corner_radius;
    float _e612 = edge_sharpness;
    corner_distance = vec2(max((_e610 / 1000.0), ((1.0 - _e612) * 0.01)));
    vec2 _e617 = corner_distance;
    vec2 _e618 = new_coord;
    vec2 _e619 = corner_distance;
    new_coord = (_e617 - min(_e618, _e619));
    vec2 _e622 = new_coord;
    vec2 _e623 = new_coord;
    distance_ = sqrt(dot(_e622, _e623));
    float _e627 = corner_distance[0u];
    float _e628 = distance_;
    float _e630 = edge_sharpness;
    return clamp(((_e627 - _e628) * ((_e630 * 500.0) + 100.0)), 0.0, 1.0);
}

float HHLP_EasePowerOut_u0028_f1_u003b_f1_u003b(inout float x, inout float in_exponent) {
    float _e598 = x;
    x = (1.0 - max(0.0, min(_e598, 1.0)));
    float _e602 = x;
    float _e603 = in_exponent;
    return (1.0 - pow(_e602, _e603));
}

vec4 HSM_ApplyScanlineMask_u0028_vf4_u003b_vf2_u003b_vf2_u003b_vf2_u003b_vf2_u003b_f1_u003b(inout vec4 in_color, inout vec2 screen_scale, inout vec2 in_coord_1, inout vec2 in_screen_curved_coord, inout vec2 in_tube_curved_coord, inout float in_scanline_opacity) {
    float scanline_roll_offset = 0.0;
    float scan_axis_pos = 0.0;
    float local = 0.0;
    vec2 screen_size = vec2(0.0);
    float scan_axis_screen_scale_res = 0.0;
    float local_1 = 0.0;
    float cropped_rotated_scan_res = 0.0;
    float local_2 = 0.0;
    float simulated_scanline_res = 0.0;
    float local_3 = 0.0;
    float scanline_size = 0.0;
    float scan = 0.0;
    float color_brightness_modulation = 0.0;
    float param = 0.0;
    float param_1 = 0.0;
    float scanline_mask = 0.0;
    float final_scanline_mask = 0.0;
    float param_2 = 0.0;
    float param_3 = 0.0;
    vec4 masked_color = vec4(0.0);
    vec4 crt_darkened_color = vec4(0.0);
    float softened_tube_mask = 0.0;
    vec2 param_4 = vec2(0.0);
    float param_5 = 0.0;
    float param_6 = 0.0;
    float param_7 = 0.0;
    vec4 out_color = vec4(0.0);
    vec2 _e629 = in_coord_1;
    vec2 _e630 = in_screen_curved_coord;
    float _e632 = _group_0_binding_0_fs.HSM_FAKE_SCANLINE_CURVATURE;
    in_coord_1 = mix(_e629, _e630, vec2((_e632 / 100.0)));
    uint _e637 = _group_0_binding_0_fs.FrameCount;
    float _e638 = float(_e637);
    float _e645 = _group_0_binding_0_fs.HSM_FAKE_SCANLINE_ROLL;
    scanline_roll_offset = ((((_e638 - (floor((_e638 / 1280.0)) * 1280.0)) / 1280.0) * _e645) / 100.0);
    float _e648 = USE_VERTICAL_SCANLINES;
    if ((_e648 > 0.5)) {
        float _e651 = in_coord_1[0u];
        local = _e651;
    } else {
        float _e653 = in_coord_1[1u];
        local = _e653;
    }
    float _e654 = local;
    scan_axis_pos = _e654;
    float _e655 = scanline_roll_offset;
    float _e656 = scan_axis_pos;
    scan_axis_pos = (_e656 + _e655);
    vec4 _e659 = _group_0_binding_0_fs.OutputSize;
    vec2 _e661 = screen_scale;
    screen_size = (_e659.xy * _e661);
    float _e663 = USE_VERTICAL_SCANLINES;
    if ((_e663 > 0.5)) {
        float _e666 = screen_size[0u];
        local_1 = _e666;
    } else {
        float _e668 = screen_size[1u];
        local_1 = _e668;
    }
    float _e669 = local_1;
    scan_axis_screen_scale_res = _e669;
    float _e670 = USE_VERTICAL_SCANLINES;
    if ((_e670 > 0.5)) {
        float _e673 = CROPPED_ROTATED_SIZE[0u];
        local_2 = _e673;
    } else {
        float _e675 = CROPPED_ROTATED_SIZE[1u];
        local_2 = _e675;
    }
    float _e676 = local_2;
    cropped_rotated_scan_res = _e676;
    float _e678 = _group_0_binding_0_fs.HSM_FAKE_SCANLINE_RES_MODE;
    if ((_e678 > 0.5)) {
        float _e681 = _group_0_binding_0_fs.HSM_FAKE_SCANLINE_RES;
        local_3 = _e681;
    } else {
        float _e682 = cropped_rotated_scan_res;
        local_3 = _e682;
    }
    float _e683 = local_3;
    simulated_scanline_res = _e683;
    float _e684 = scan_axis_screen_scale_res;
    float _e685 = simulated_scanline_res;
    scanline_size = (_e684 / _e685);
    float _e688 = _group_0_binding_0_fs.HSM_FAKE_SCANLINE_INT_SCALE;
    if ((_e688 == 1.0)) {
        float _e690 = scanline_size;
        scanline_size = ceil(_e690);
    }
    float _e692 = scan_axis_pos;
    float _e693 = scan_axis_screen_scale_res;
    float _e695 = scanline_size;
    float _e696 = ((_e692 * _e693) + _e695);
    float _e697 = scanline_size;
    float _e702 = scanline_size;
    scan = ((_e696 - (floor((_e696 / _e697)) * _e697)) / _e702);
    float _e705 = in_color[0u];
    float _e707 = in_color[1u];
    float _e710 = in_color[2u];
    param = smoothstep(0.4, 0.99, (((_e705 + _e707) + _e710) / 3.0));
    param_1 = 2.0;
    float _e714 = HHLP_EasePowerOut_u0028_f1_u003b_f1_u003b(param, param_1);
    color_brightness_modulation = _e714;
    float _e715 = scan;
    scanline_mask = (1.0 - (abs((_e715 - 0.5)) * 2.0));
    float _e720 = scanline_mask;
    scanline_mask = pow((1.0 - _e720), 1.0);
    float _e723 = scanline_mask;
    final_scanline_mask = clamp((1.0 * _e723), 0.0, 1.0);
    float _e727 = in_color[0u];
    float _e729 = in_color[1u];
    float _e732 = in_color[2u];
    param_2 = smoothstep(0.4, 4.5, (((_e727 + _e729) + _e732) / 3.0));
    param_3 = 2.0;
    float _e736 = HHLP_EasePowerOut_u0028_f1_u003b_f1_u003b(param_2, param_3);
    color_brightness_modulation = _e736;
    float _e737 = final_scanline_mask;
    float _e738 = color_brightness_modulation;
    float _e740 = in_scanline_opacity;
    final_scanline_mask = clamp(mix(1.0, mix(_e737, 1.0, _e738), _e740), 0.0, 1.0);
    vec4 _e743 = in_color;
    masked_color = _e743;
    float _e744 = in_scanline_opacity;
    vec4 _e747 = masked_color;
    masked_color = (_e747 * (1.0 + (0.5 * _e744)));
    float _e749 = final_scanline_mask;
    vec4 _e750 = masked_color;
    masked_color = clamp((_e750 * _e749), vec4(0.0), vec4(1.0));
    float _e756 = in_color[3u];
    masked_color[3u] = _e756;
    vec4 _e758 = in_color;
    vec4 _e759 = in_color;
    float _e762 = _group_0_binding_0_fs.HSM_FAKE_SCANLINE_OPACITY;
    crt_darkened_color = mix(_e758, (_e759 * 0.9), vec4((_e762 / 100.0)));
    vec2 _e766 = in_tube_curved_coord;
    float _e772 = HSM_BZL_INNER_CORNER_RADIUS_SCALE;
    float _e774 = _group_0_binding_0_fs.HSM_GLOBAL_CORNER_RADIUS;
    param_4 = (((_e766 - vec2(0.5)) * 0.995) + vec2(0.5));
    float _e776 = TUBE_DIFFUSE_ASPECT;
    param_5 = _e776;
    param_6 = (_e772 * _e774);
    param_7 = 0.05;
    float _e777 = HSM_GetCornerMask_u0028_vf2_u003b_f1_u003b_f1_u003b_f1_u003b(param_4, param_5, param_6, param_7);
    softened_tube_mask = _e777;
    vec4 _e778 = crt_darkened_color;
    vec4 _e779 = masked_color;
    float _e780 = softened_tube_mask;
    out_color = mix(_e778, _e779, vec4(_e780));
    vec4 _e783 = out_color;
    return clamp(_e783, vec4(0.0), vec4(1.0));
}

vec2 HSM_GetInverseScaledCoord_u0028_vf2_u003b_vf2_u003b(inout vec2 in_coord_2, inout vec2 in_scale) {
    vec2 middle = vec2(0.0);
    vec2 diff = vec2(0.0);
    vec2 screen_inverse_scale = vec2(0.0);
    vec2 scaled_coord = vec2(0.0);
    middle = vec2(0.49999, 0.49999);
    vec2 _e602 = in_coord_2;
    vec2 _e603 = middle;
    diff = (_e602 - _e603);
    vec2 _e605 = in_scale;
    screen_inverse_scale = (vec2(1.0) / _e605);
    vec2 _e608 = middle;
    vec2 _e609 = diff;
    vec2 _e610 = screen_inverse_scale;
    scaled_coord = (_e608 + (_e609 * _e610));
    vec2 _e613 = scaled_coord;
    return _e613;
}

vec2 HSM_GetCrtPiCurvedCoord_u0028_vf2_u003b_vf2_u003b(inout vec2 in_coord_3, inout vec2 in_curvature) {
    vec2 barrelScale = vec2(0.0);
    float rsq = 0.0;
    float local_4 = 0.0;
    vec2 _e601 = in_curvature;
    in_curvature = (_e601 * 5.0);
    vec2 _e603 = in_curvature;
    barrelScale = (vec2(1.0) - (_e603 * 0.23));
    vec2 _e607 = in_coord_3;
    in_coord_3 = (_e607 - vec2(0.5, 0.5));
    float _e610 = in_coord_3[0u];
    float _e612 = in_coord_3[0u];
    float _e614 = HSM_CURVATURE_MODE;
    if ((_e614 == 2.0)) {
        local_4 = 0.0;
    } else {
        float _e617 = in_coord_3[1u];
        float _e619 = in_coord_3[1u];
        local_4 = (_e617 * _e619);
    }
    float _e621 = local_4;
    rsq = ((_e610 * _e612) + _e621);
    vec2 _e623 = in_coord_3;
    vec2 _e624 = in_curvature;
    float _e625 = rsq;
    vec2 _e628 = in_coord_3;
    in_coord_3 = (_e628 + (_e623 * (_e624 * _e625)));
    vec2 _e630 = barrelScale;
    vec2 _e631 = in_coord_3;
    in_coord_3 = (_e631 * _e630);
    vec2 _e633 = in_coord_3;
    in_coord_3 = (_e633 + vec2(0.5, 0.5));
    vec2 _e635 = in_coord_3;
    return _e635;
}

vec2 HSM_Get2DCurvedCoord_u0028_vf2_u003b_vf2_u003b(inout vec2 in_coord_4, inout vec2 curvature_values) {
    vec2 ctr_curved_coord = vec2(0.0);
    vec2 param_8 = vec2(0.0);
    vec2 param_9 = vec2(0.0);
    vec2 right_edge_curved_ctr_coord = vec2(0.0);
    vec2 param_10 = vec2(0.0);
    vec2 param_11 = vec2(0.0);
    vec2 bottom_edge_curved_ctr_coord = vec2(0.0);
    vec2 param_12 = vec2(0.0);
    vec2 param_13 = vec2(0.0);
    ctr_curved_coord = vec2(0.0, 0.0);
    vec2 _e607 = in_coord_4;
    param_8 = _e607;
    vec2 _e608 = curvature_values;
    param_9 = _e608;
    vec2 _e609 = HSM_GetCrtPiCurvedCoord_u0028_vf2_u003b_vf2_u003b(param_8, param_9);
    ctr_curved_coord = (_e609 - vec2(0.5));
    param_10 = vec2(1.0, 0.5);
    vec2 _e612 = curvature_values;
    param_11 = _e612;
    vec2 _e613 = HSM_GetCrtPiCurvedCoord_u0028_vf2_u003b_vf2_u003b(param_10, param_11);
    right_edge_curved_ctr_coord = (_e613 - vec2(0.5));
    float _e617 = ctr_curved_coord[0u];
    float _e620 = right_edge_curved_ctr_coord[0u];
    ctr_curved_coord[0u] = ((_e617 * 0.5) / _e620);
    param_12 = vec2(0.5, 1.0);
    vec2 _e623 = curvature_values;
    param_13 = _e623;
    vec2 _e624 = HSM_GetCrtPiCurvedCoord_u0028_vf2_u003b_vf2_u003b(param_12, param_13);
    bottom_edge_curved_ctr_coord = (_e624 - vec2(0.5));
    float _e628 = ctr_curved_coord[1u];
    float _e631 = bottom_edge_curved_ctr_coord[1u];
    ctr_curved_coord[1u] = ((_e628 * 0.5) / _e631);
    vec2 _e634 = ctr_curved_coord;
    return (_e634 + vec2(0.5));
}

vec2 HSM_GetCurvatureValues_u0028_f1_u003b(inout float screen_aspect_1) {
    vec2 curvature_values_1 = vec2(0.0);
    vec2 local_5 = vec2(0.0);
    float _e599 = screen_aspect_1;
    if ((_e599 < 1.0)) {
        float _e602 = _group_0_binding_0_fs.HSM_CURVATURE_2D_SCALE_SHORT_AXIS;
        float _e608 = _group_0_binding_0_fs.HSM_CURVATURE_2D_SCALE_LONG_AXIS;
        local_5 = vec2(((((2.0 * _e602) / 100.0) * 2.0) / 100.0), (((_e608 / 100.0) * 3.0) / 100.0));
    } else {
        float _e614 = _group_0_binding_0_fs.HSM_CURVATURE_2D_SCALE_LONG_AXIS;
        float _e619 = _group_0_binding_0_fs.HSM_CURVATURE_2D_SCALE_SHORT_AXIS;
        local_5 = vec2((((_e614 / 100.0) * 3.0) / 100.0), ((((2.0 * _e619) / 100.0) * 2.0) / 100.0));
    }
    vec2 _e625 = local_5;
    curvature_values_1 = _e625;
    vec2 _e626 = curvature_values_1;
    return _e626;
}

vec2 HSM_GetCurvedCoord_u0028_vf2_u003b_f1_u003b_f1_u003b(inout vec2 in_coord_5, inout float curvature_multiplier, inout float screen_aspect_2) {
    float epsilon = 0.0;
    vec2 adjusted_coord = vec2(0.0);
    float tilt_angle_y = 0.0;
    float tilt_angle_x = 0.0;
    float pin_inner_edge = 0.0;
    vec2 curved_coord = vec2(0.0);
    vec2 curvature_values_2 = vec2(0.0);
    float param_14 = 0.0;
    vec2 param_15 = vec2(0.0);
    vec2 param_16 = vec2(0.0);
    float _e609 = HSM_CURVATURE_MODE;
    float _e610 = CURVATURE_MODE_OFF;
    if ((_e609 == _e610)) {
        vec2 _e612 = in_coord_5;
        return _e612;
    }
    epsilon = 0.002;
    vec2 _e613 = in_coord_5;
    adjusted_coord = _e613;
    float _e614 = HSM_CURVATURE_3D_TILT_ANGLE_Y;
    tilt_angle_y = _e614;
    float _e615 = HSM_CURVATURE_3D_TILT_ANGLE_X;
    tilt_angle_x = _e615;
    pin_inner_edge = 0.0;
    curved_coord = vec2(0.0, 0.0);
    float _e616 = curvature_multiplier;
    float _e617 = screen_aspect_2;
    param_14 = _e617;
    vec2 _e618 = HSM_GetCurvatureValues_u0028_f1_u003b(param_14);
    curvature_values_2 = (_e618 * _e616);
    vec2 _e620 = adjusted_coord;
    param_15 = _e620;
    vec2 _e621 = curvature_values_2;
    param_16 = _e621;
    vec2 _e622 = HSM_Get2DCurvedCoord_u0028_vf2_u003b_vf2_u003b(param_15, param_16);
    curved_coord = _e622;
    vec2 _e623 = curved_coord;
    return _e623;
}

vec2 HSM_GetTubeCurvedCoord_u0028_vf2_u003b_f1_u003b_vf2_u003b_vf2_u003b_f1_u003b_f1_u003b(inout vec2 screen_coord, inout float curvature_scale, inout vec2 screen_scale_1, inout vec2 tube_scale, inout float screen_aspect_3, inout float apply_black_edge_offset) {
    vec2 black_edge_scale_offset = vec2(0.0);
    vec2 tube_curved_coord = vec2(0.0);
    vec2 curvature_values_3 = vec2(0.0);
    vec2 local_6 = vec2(0.0);
    vec2 param_17 = vec2(0.0);
    vec2 param_18 = vec2(0.0);
    vec2 param_19 = vec2(0.0);
    float param_20 = 0.0;
    float param_21 = 0.0;
    vec2 param_22 = vec2(0.0);
    vec2 param_23 = vec2(0.0);
    vec2 _e613 = tube_scale;
    vec2 _e614 = screen_scale_1;
    black_edge_scale_offset = (_e613 / _e614);
    tube_curved_coord = vec2(0.5, 0.5);
    float _e617 = _group_0_binding_0_fs.HSM_BZL_USE_INDEPENDENT_CURVATURE;
    if ((_e617 == 1.0)) {
        float _e619 = screen_aspect_3;
        if ((_e619 < 1.0)) {
            float _e622 = _group_0_binding_0_fs.HSM_BZL_INDEPENDENT_CURVATURE_SCALE_SHORT_AXIS;
            float _e628 = _group_0_binding_0_fs.HSM_BZL_INDEPENDENT_CURVATURE_SCALE_LONG_AXIS;
            local_6 = vec2(((((2.0 * _e622) / 100.0) * 2.0) / 100.0), (((_e628 / 100.0) * 3.0) / 100.0));
        } else {
            float _e634 = _group_0_binding_0_fs.HSM_BZL_INDEPENDENT_CURVATURE_SCALE_LONG_AXIS;
            float _e639 = _group_0_binding_0_fs.HSM_BZL_INDEPENDENT_CURVATURE_SCALE_SHORT_AXIS;
            local_6 = vec2((((_e634 / 100.0) * 3.0) / 100.0), ((((2.0 * _e639) / 100.0) * 2.0) / 100.0));
        }
        vec2 _e645 = local_6;
        curvature_values_3 = _e645;
        float _e646 = curvature_scale;
        float _e648 = _group_0_binding_0_fs.HSM_BZL_INNER_CURVATURE_SCALE;
        vec2 _e651 = curvature_values_3;
        curvature_values_3 = (_e651 * ((_e646 * _e648) / 100.0));
        vec2 _e653 = screen_coord;
        param_17 = _e653;
        vec2 _e654 = curvature_values_3;
        param_18 = _e654;
        vec2 _e655 = HSM_Get2DCurvedCoord_u0028_vf2_u003b_vf2_u003b(param_17, param_18);
        tube_curved_coord = _e655;
    } else {
        float _e656 = curvature_scale;
        float _e658 = _group_0_binding_0_fs.HSM_BZL_INNER_CURVATURE_SCALE;
        vec2 _e661 = screen_coord;
        param_19 = _e661;
        param_20 = ((_e656 * _e658) / 100.0);
        float _e662 = screen_aspect_3;
        param_21 = _e662;
        vec2 _e663 = HSM_GetCurvedCoord_u0028_vf2_u003b_f1_u003b_f1_u003b(param_19, param_20, param_21);
        tube_curved_coord = _e663;
    }
    float _e664 = apply_black_edge_offset;
    if ((_e664 == 1.0)) {
        vec2 _e666 = tube_curved_coord;
        param_22 = _e666;
        vec2 _e667 = black_edge_scale_offset;
        param_23 = _e667;
        vec2 _e668 = HSM_GetInverseScaledCoord_u0028_vf2_u003b_vf2_u003b(param_22, param_23);
        tube_curved_coord = _e668;
    }
    vec2 _e669 = tube_curved_coord;
    return _e669;
}

bool HSM_GetUseFakeScanlines_u0028_() {
    float scane_axis_core_res = 0.0;
    bool phi_2268_ = false;
    bool phi_2269_ = false;
    bool phi_2270_ = false;
    float _e597 = USE_VERTICAL_SCANLINES;
    float _e599 = CROPPED_ROTATED_SIZE_WITH_RES_MULT[0u];
    float _e601 = USE_VERTICAL_SCANLINES;
    float _e604 = CROPPED_ROTATED_SIZE_WITH_RES_MULT[1u];
    scane_axis_core_res = ((_e597 * _e599) + ((1.0 - _e601) * _e604));
    float _e608 = _group_0_binding_0_fs.HSM_FAKE_SCANLINE_OPACITY;
    bool _e610 = ((_e608 / 100.0) > 0.001);
    phi_2270_ = _e610;
    if (_e610) {
        float _e612 = _group_0_binding_0_fs.HSM_FAKE_SCANLINE_MODE;
        bool _e613 = (_e612 == 1.0);
        phi_2269_ = _e613;
        if (!(_e613)) {
            float _e616 = _group_0_binding_0_fs.HSM_FAKE_SCANLINE_MODE;
            bool _e617 = (_e616 == 2.0);
            phi_2268_ = _e617;
            if (_e617) {
                float _e618 = scane_axis_core_res;
                float _e620 = _group_0_binding_0_fs.HSM_INTERLACE_TRIGGER_RES;
                phi_2268_ = (_e618 > _e620);
            }
            bool _e623 = phi_2268_;
            phi_2269_ = _e623;
        }
        bool _e625 = phi_2269_;
        phi_2270_ = _e625;
    }
    bool _e627 = phi_2270_;
    return _e627;
}

vec3 gc_u0028_vf3_u003b(inout vec3 c) {
    float mc = 0.0;
    float mg = 0.0;
    float _e600 = c[0u];
    float _e602 = c[1u];
    float _e605 = c[2u];
    mc = max(max(_e600, _e602), _e605);
    float _e607 = mc;
    float _e609 = _group_0_binding_0_fs.gamma_c;
    mg = pow(_e607, (1.0 / _e609));
    vec3 _e612 = c;
    float _e613 = mg;
    float _e615 = mc;
    return ((_e612 * _e613) / vec3((_e615 + 1e-10)));
}

vec3 plant_u0028_vf3_u003b_f1_u003b(inout vec3 tar, inout float r) {
    float t = 0.0;
    float _e600 = tar[0u];
    float _e602 = tar[1u];
    float _e605 = tar[2u];
    t = (max(max(_e600, _e602), _e605) + 1e-5);
    vec3 _e608 = tar;
    float _e609 = r;
    float _e611 = t;
    return ((_e608 * _e609) / vec3(_e611));
}

vec3 sw2_u0028_f1_u003b_f1_u003b_f1_u003b_vf3_u003b(inout float x_1, inout float color, inout float scanline, inout vec3 c_1) {
    float tmp = 0.0;
    vec3 sat = vec3(0.0);
    float ex = 0.0;
    float _e603 = color;
    float _e607 = _group_0_binding_0_fs.beam_min;
    float _e610 = _group_0_binding_0_fs.beam_max;
    float _e611 = color;
    tmp = mix(((2.5 - (0.5 * _e603)) * _e607), _e610, _e611);
    float _e614 = _group_0_binding_0_fs.scans;
    vec3 _e618 = c_1;
    sat = mix((vec3(1.0, 1.0, 1.0) + vec3((1.5 * _e614))), vec3(1.0, 1.0, 1.0), _e618);
    float _e621 = _group_0_binding_0_fs.beam_max;
    float _e622 = tmp;
    float _e623 = x_1;
    float _e624 = color;
    tmp = mix(_e621, _e622, pow(_e623, (_e624 + 0.3)));
    float _e628 = x_1;
    float _e629 = tmp;
    ex = (_e628 * _e629);
    float _e631 = scanline;
    float _e633 = ex;
    float _e635 = ex;
    vec3 _e637 = sat;
    return exp2((_e637 * ((-(_e631) * _e633) * _e635)));
}

vec3 sw1_u0028_f1_u003b_f1_u003b_f1_u003b_vf3_u003b(inout float x_2, inout float color_1, inout float scanline_1, inout vec3 c_2) {
    vec3 sat_1 = vec3(0.0);
    float tmp_1 = 0.0;
    float ex_1 = 0.0;
    float _e603 = x_2;
    float _e605 = _group_0_binding_0_fs.beam_min;
    float _e606 = x_2;
    float _e608 = x_2;
    float _e609 = color_1;
    x_2 = mix(_e603, (_e605 * _e606), max((_e608 - (0.4 * _e609)), 0.0));
    float _e615 = _group_0_binding_0_fs.scans;
    vec3 _e619 = c_2;
    sat_1 = mix((vec3(1.0, 1.0, 1.0) + vec3((1.5 * _e615))), vec3(1.0, 1.0, 1.0), _e619);
    float _e622 = _group_0_binding_0_fs.beam_min;
    float _e625 = _group_0_binding_0_fs.beam_max;
    float _e626 = color_1;
    tmp_1 = mix((1.2 * _e622), _e625, _e626);
    float _e628 = x_2;
    float _e629 = tmp_1;
    ex_1 = (_e628 * _e629);
    float _e631 = scanline_1;
    float _e633 = ex_1;
    float _e635 = ex_1;
    vec3 _e637 = sat_1;
    return exp2((_e637 * ((-(_e631) * _e633) * _e635)));
}

vec3 sw0_u0028_f1_u003b_f1_u003b_f1_u003b_vf3_u003b(inout float x_3, inout float color_2, inout float scanline_2, inout vec3 c_3) {
    float tmp_2 = 0.0;
    vec3 sat_2 = vec3(0.0);
    float ex_2 = 0.0;
    float local_7 = 0.0;
    float _e605 = _group_0_binding_0_fs.beam_min;
    float _e607 = _group_0_binding_0_fs.beam_max;
    float _e608 = color_2;
    tmp_2 = mix(_e605, _e607, _e608);
    float _e611 = _group_0_binding_0_fs.scans;
    vec3 _e615 = c_3;
    sat_2 = mix((vec3(1.0, 1.0, 1.0) + vec3((1.5 * _e611))), vec3(1.0, 1.0, 1.0), _e615);
    float _e617 = x_3;
    float _e618 = tmp_2;
    ex_2 = (_e617 * _e618);
    float _e621 = _group_0_binding_0_fs.gsl;
    if ((_e621 > -0.5)) {
        float _e623 = ex_2;
        float _e624 = ex_2;
        local_7 = (_e623 * _e624);
    } else {
        float _e626 = ex_2;
        float _e627 = ex_2;
        float _e629 = ex_2;
        float _e630 = ex_2;
        float _e632 = ex_2;
        local_7 = mix((_e626 * _e627), ((_e629 * _e630) * _e632), 0.4);
    }
    float _e635 = local_7;
    ex_2 = _e635;
    float _e636 = scanline_2;
    float _e638 = ex_2;
    vec3 _e640 = sat_2;
    return exp2((_e640 * (-(_e636) * _e638)));
}

float st_u0028_f1_u003b(inout float x_4) {
    float _e597 = x_4;
    float _e599 = x_4;
    return exp2(((-10.0 * _e597) * _e599));
}

float HHLP_EasePowerIn_u0028_f1_u003b_f1_u003b(inout float x_5, inout float in_exponent_1) {
    float _e598 = x_5;
    x_5 = max(0.0, min(_e598, 1.0));
    float _e601 = x_5;
    float _e602 = in_exponent_1;
    return pow(_e601, _e602);
}

float HSM_GetRasterBloomScale_u0028_f1_u003b_f1_u003b_f1_u003b(inout float raster_bloom_overscan_mode, inout float raster_bloom_mult, inout float screen_avg_luma) {
    float neutral_range = 0.0;
    float bloom_scale = 0.0;
    float neutral_center = 0.0;
    float neutral_min = 0.0;
    float neutral_max = 0.0;
    float adjusted_luma = 0.0;
    float param_24 = 0.0;
    float param_25 = 0.0;
    float param_26 = 0.0;
    float param_27 = 0.0;
    bool phi_2571_ = false;
    float _e610 = _group_0_binding_0_fs.HSM_OVERSCAN_RASTER_BLOOM_NEUTRAL_RANGE;
    neutral_range = _e610;
    bloom_scale = 1.0;
    float _e612 = _group_0_binding_0_fs.HSM_OVERSCAN_RASTER_BLOOM_NEUTRAL_RANGE_CENTER;
    neutral_center = _e612;
    float _e613 = neutral_center;
    float _e614 = neutral_range;
    neutral_min = (_e613 - _e614);
    float _e616 = neutral_center;
    float _e617 = neutral_range;
    neutral_max = (_e616 + _e617);
    float _e619 = neutral_center;
    adjusted_luma = _e619;
    float _e620 = screen_avg_luma;
    float _e621 = neutral_range;
    bool _e623 = (_e620 < (0.5 - _e621));
    phi_2571_ = _e623;
    if (!(_e623)) {
        float _e625 = screen_avg_luma;
        float _e626 = neutral_range;
        phi_2571_ = (_e625 > (0.5 + _e626));
    }
    bool _e630 = phi_2571_;
    if (_e630) {
        float _e631 = screen_avg_luma;
        float _e632 = neutral_min;
        if ((_e631 < _e632)) {
            float _e634 = neutral_center;
            float _e635 = neutral_min;
            float _e636 = screen_avg_luma;
            param_24 = smoothstep(0.0, _e635, _e636);
            param_25 = 2.0;
            float _e638 = HHLP_EasePowerIn_u0028_f1_u003b_f1_u003b(param_24, param_25);
            adjusted_luma = (_e634 * _e638);
        }
        float _e640 = screen_avg_luma;
        float _e641 = neutral_max;
        if ((_e640 > _e641)) {
            float _e643 = neutral_center;
            float _e644 = neutral_center;
            float _e646 = neutral_max;
            float _e647 = screen_avg_luma;
            param_26 = smoothstep(_e646, 1.0, _e647);
            param_27 = 2.0;
            float _e649 = HHLP_EasePowerOut_u0028_f1_u003b_f1_u003b(param_26, param_27);
            adjusted_luma = (_e643 + ((1.0 - _e644) * _e649));
        }
    }
    float _e652 = raster_bloom_mult;
    float _e653 = raster_bloom_overscan_mode;
    float _e656 = adjusted_luma;
    bloom_scale = (1.0 + (_e652 * ((1.0 - (0.5 * _e653)) - _e656)));
    float _e660 = bloom_scale;
    return _e660;
}

vec2 HSM_ApplyRasterBloomOverscan_u0028_vf2_u003b_f1_u003b_f1_u003b_f1_u003b(inout vec2 in_coord_6, inout float raster_bloom_overscan_mode_1, inout float raster_bloom_mult_1, inout float screen_avg_luma_1) {
    vec2 ctr_coord = vec2(0.0);
    float raster_bloom_factor = 0.0;
    float param_28 = 0.0;
    float param_29 = 0.0;
    float param_30 = 0.0;
    vec2 _e605 = in_coord_6;
    ctr_coord = ((_e605 * 2.0) - vec2(1.0));
    float _e609 = raster_bloom_overscan_mode_1;
    param_28 = _e609;
    float _e610 = raster_bloom_mult_1;
    param_29 = _e610;
    float _e611 = screen_avg_luma_1;
    param_30 = _e611;
    float _e612 = HSM_GetRasterBloomScale_u0028_f1_u003b_f1_u003b_f1_u003b(param_28, param_29, param_30);
    raster_bloom_factor = _e612;
    float _e613 = raster_bloom_factor;
    vec2 _e615 = ctr_coord;
    ctr_coord = (_e615 * vec2(_e613));
    vec2 _e617 = ctr_coord;
    return ((_e617 * 0.5) + vec2(0.5));
}

vec2 HSM_ApplyOverscan_u0028_vf2_u003b_f1_u003b_f1_u003b(inout vec2 in_coord_7, inout float overscan_x, inout float overscan_y) {
    vec2 ctr_coord_1 = vec2(0.0);
    vec2 _e600 = in_coord_7;
    ctr_coord_1 = ((_e600 * 2.0) - vec2(1.0));
    float _e604 = overscan_x;
    float _e605 = overscan_y;
    vec2 _e609 = ctr_coord_1;
    ctr_coord_1 = (_e609 / (vec2(_e604, _e605) + vec2(1.0)));
    vec2 _e611 = ctr_coord_1;
    return ((_e611 * 0.5) + vec2(0.5));
}

vec2 HSM_GetMirrorWrappedCoord_u0028_vf2_u003b(inout vec2 in_coord_8) {
    vec2 ctr_coord_2 = vec2(0.0);
    vec2 ctr_mirror_coord = vec2(0.0);
    float mirror_x = 0.0;
    float mirror_y = 0.0;
    bool phi_2030_ = false;
    vec2 _e601 = in_coord_8;
    ctr_coord_2 = (_e601 - vec2(0.5));
    float _e605 = ctr_coord_2[0u];
    bool _e607 = (abs(_e605) > 0.5);
    phi_2030_ = _e607;
    if (!(_e607)) {
        float _e610 = ctr_coord_2[1u];
        phi_2030_ = (abs(_e610) > 0.5);
    }
    bool _e614 = phi_2030_;
    if (_e614) {
        vec2 _e615 = ctr_coord_2;
        float _e616 = HSM_SCREEN_REFLECTION_SCALE;
        float _e621 = HSM_SCREEN_REFLECTION_POS_X;
        float _e622 = HSM_SCREEN_REFLECTION_POS_Y;
        in_coord_8 = (((_e615 / vec2(_e616)) + vec2(0.5)) + vec2(_e621, _e622));
    }
    vec2 _e625 = in_coord_8;
    vec2 _e626 = vec2(2.0);
    in_coord_8 = (_e625 - (floor((_e625 / _e626)) * _e626));
    vec2 _e631 = in_coord_8;
    ctr_mirror_coord = (_e631 - vec2(0.5));
    float _e635 = ctr_mirror_coord[0u];
    mirror_x = clamp((clamp((abs(_e635) - 0.5), 0.0, 1.0) * 100000.0), 0.0, 1.0);
    float _e642 = ctr_mirror_coord[1u];
    mirror_y = clamp((clamp((abs(_e642) - 0.5), 0.0, 1.0) * 100000.0), 0.0, 1.0);
    float _e649 = ctr_mirror_coord[0u];
    float _e650 = mirror_x;
    float _e653 = ctr_mirror_coord[0u];
    float _e657 = ctr_mirror_coord[0u];
    ctr_mirror_coord[0u] = (_e649 - (((_e650 * 2.0) * sign(_e653)) * (abs(_e657) - 0.5)));
    float _e664 = ctr_mirror_coord[1u];
    float _e665 = mirror_y;
    float _e668 = ctr_mirror_coord[1u];
    float _e672 = ctr_mirror_coord[1u];
    ctr_mirror_coord[1u] = (_e664 - (((_e665 * 2.0) * sign(_e668)) * (abs(_e672) - 0.5)));
    vec2 _e678 = ctr_mirror_coord;
    return (_e678 + vec2(0.5));
}

bool HHLP_IsOutsideCoordSpace_u0028_vf2_u003b(inout vec2 in_coord_9) {
    bool phi_1224_ = false;
    float _e598 = in_coord_9[0u];
    bool _e601 = (abs((_e598 - 0.5)) > 0.501);
    phi_1224_ = _e601;
    if (!(_e601)) {
        float _e604 = in_coord_9[1u];
        phi_1224_ = (abs((_e604 - 0.5)) > 0.501);
    }
    bool _e609 = phi_1224_;
    return _e609;
}

vec2 HSM_GetCRTShaderCurvedCoord_u0028_vf2_u003b(inout vec2 in_coord_10) {
    vec2 out_coord = vec2(0.0);
    vec2 param_31 = vec2(0.0);
    float param_32 = 0.0;
    float param_33 = 0.0;
    vec2 param_34 = vec2(0.0);
    vec2 tube_scale_ratio = vec2(0.0);
    vec2 param_35 = vec2(0.0);
    float param_36 = 0.0;
    float param_37 = 0.0;
    vec2 _e606 = in_coord_10;
    param_31 = _e606;
    param_32 = 1.0;
    float _e607 = SCREEN_ASPECT;
    param_33 = _e607;
    vec2 _e608 = HSM_GetCurvedCoord_u0028_vf2_u003b_f1_u003b_f1_u003b(param_31, param_32, param_33);
    out_coord = _e608;
    vec2 _e609 = out_coord;
    param_34 = _e609;
    bool _e610 = HHLP_IsOutsideCoordSpace_u0028_vf2_u003b(param_34);
    if (_e610) {
        vec2 _e611 = TUBE_SCALE;
        vec2 _e612 = SCREEN_SCALE;
        tube_scale_ratio = (_e611 / _e612);
        vec2 _e614 = out_coord;
        vec2 _e617 = tube_scale_ratio;
        out_coord = (((_e614 - vec2(0.5)) / _e617) + vec2(0.5));
    } else {
        float _e621 = HSM_CRT_CURVATURE_SCALE;
        if ((_e621 < 100.0)) {
            vec2 _e623 = in_coord_10;
            param_35 = _e623;
            float _e624 = HSM_CRT_CURVATURE_SCALE;
            param_36 = _e624;
            float _e625 = SCREEN_ASPECT;
            param_37 = _e625;
            vec2 _e626 = HSM_GetCurvedCoord_u0028_vf2_u003b_f1_u003b_f1_u003b(param_35, param_36, param_37);
            out_coord = _e626;
        }
    }
    vec2 _e627 = out_coord;
    return _e627;
}

vec2 HSM_GetCrtShaderFinalCoordExtraVariables_u0028_vf2_u003b_vf2_u003b_f1_u003b_vf2_u003b_vf2_u003b_vf2_u003b_vf2_u003b(inout vec2 screen_coord_1, inout vec2 screen_scale_2, inout float raster_bloom_avg_lum, inout vec2 screen_curved_coord, inout vec2 screen_curved_coord_with_overscan, inout vec2 screen_coord_with_overscan, inout vec2 screen_scale_with_overscan) {
    vec2 param_38 = vec2(0.0);
    vec2 screen_curved_coord_with_overscan_and_mirror = vec2(0.0);
    vec2 param_39 = vec2(0.0);
    vec2 param_40 = vec2(0.0);
    float param_41 = 0.0;
    float param_42 = 0.0;
    vec2 param_43 = vec2(0.0);
    float param_44 = 0.0;
    float param_45 = 0.0;
    float param_46 = 0.0;
    vec2 param_47 = vec2(0.0);
    float param_48 = 0.0;
    float param_49 = 0.0;
    vec2 param_50 = vec2(0.0);
    float param_51 = 0.0;
    float param_52 = 0.0;
    float param_53 = 0.0;
    vec2 param_54 = vec2(0.0);
    float param_55 = 0.0;
    float param_56 = 0.0;
    float param_57 = 0.0;
    float param_58 = 0.0;
    float param_59 = 0.0;
    float param_60 = 0.0;
    vec2 param_61 = vec2(0.0);
    float param_62 = 0.0;
    float param_63 = 0.0;
    vec2 _e630 = screen_coord_1;
    param_38 = _e630;
    vec2 _e631 = HSM_GetCRTShaderCurvedCoord_u0028_vf2_u003b(param_38);
    screen_curved_coord = _e631;
    vec2 _e632 = screen_curved_coord;
    param_39 = _e632;
    vec2 _e633 = HSM_GetMirrorWrappedCoord_u0028_vf2_u003b(param_39);
    screen_curved_coord_with_overscan_and_mirror = _e633;
    float _e635 = _group_0_binding_0_fs.HSM_OVERSCAN_AMOUNT;
    float _e638 = _group_0_binding_0_fs.HSM_OVERSCAN_X;
    float _e642 = _group_0_binding_0_fs.HSM_OVERSCAN_AMOUNT;
    float _e645 = _group_0_binding_0_fs.HSM_OVERSCAN_Y;
    vec2 _e648 = screen_curved_coord_with_overscan_and_mirror;
    param_40 = _e648;
    param_41 = ((_e635 / 100.0) + (_e638 / 100.0));
    param_42 = ((_e642 / 100.0) + (_e645 / 100.0));
    vec2 _e649 = HSM_ApplyOverscan_u0028_vf2_u003b_f1_u003b_f1_u003b(param_40, param_41, param_42);
    screen_curved_coord_with_overscan_and_mirror = _e649;
    float _e651 = _group_0_binding_0_fs.HSM_OVERSCAN_RASTER_BLOOM_ON;
    if ((_e651 > 0.5)) {
        float _e654 = _group_0_binding_0_fs.HSM_OVERSCAN_RASTER_BLOOM_AMOUNT;
        vec2 _e656 = screen_curved_coord_with_overscan_and_mirror;
        param_43 = _e656;
        float _e658 = _group_0_binding_0_fs.HSM_OVERSCAN_RASTER_BLOOM_MODE;
        param_44 = _e658;
        param_45 = (_e654 / 100.0);
        float _e659 = raster_bloom_avg_lum;
        param_46 = _e659;
        vec2 _e660 = HSM_ApplyRasterBloomOverscan_u0028_vf2_u003b_f1_u003b_f1_u003b_f1_u003b(param_43, param_44, param_45, param_46);
        screen_curved_coord_with_overscan_and_mirror = _e660;
    }
    float _e662 = _group_0_binding_0_fs.HSM_OVERSCAN_AMOUNT;
    float _e665 = _group_0_binding_0_fs.HSM_OVERSCAN_X;
    float _e669 = _group_0_binding_0_fs.HSM_OVERSCAN_AMOUNT;
    float _e672 = _group_0_binding_0_fs.HSM_OVERSCAN_Y;
    vec2 _e675 = screen_curved_coord;
    param_47 = _e675;
    param_48 = ((_e662 / 100.0) + (_e665 / 100.0));
    param_49 = ((_e669 / 100.0) + (_e672 / 100.0));
    vec2 _e676 = HSM_ApplyOverscan_u0028_vf2_u003b_f1_u003b_f1_u003b(param_47, param_48, param_49);
    screen_curved_coord_with_overscan = _e676;
    vec2 _e677 = screen_scale_2;
    float _e679 = _group_0_binding_0_fs.HSM_OVERSCAN_AMOUNT;
    float _e682 = _group_0_binding_0_fs.HSM_OVERSCAN_X;
    float _e686 = _group_0_binding_0_fs.HSM_OVERSCAN_AMOUNT;
    float _e689 = _group_0_binding_0_fs.HSM_OVERSCAN_Y;
    screen_scale_with_overscan = (_e677 * (vec2(((_e679 / 100.0) + (_e682 / 100.0)), ((_e686 / 100.0) + (_e689 / 100.0))) + vec2(1.0)));
    float _e697 = _group_0_binding_0_fs.HSM_OVERSCAN_RASTER_BLOOM_ON;
    if ((_e697 > 0.5)) {
        float _e700 = _group_0_binding_0_fs.HSM_OVERSCAN_RASTER_BLOOM_AMOUNT;
        vec2 _e702 = screen_curved_coord_with_overscan;
        param_50 = _e702;
        float _e704 = _group_0_binding_0_fs.HSM_OVERSCAN_RASTER_BLOOM_MODE;
        param_51 = _e704;
        param_52 = (_e700 / 100.0);
        float _e705 = raster_bloom_avg_lum;
        param_53 = _e705;
        vec2 _e706 = HSM_ApplyRasterBloomOverscan_u0028_vf2_u003b_f1_u003b_f1_u003b_f1_u003b(param_50, param_51, param_52, param_53);
        screen_curved_coord_with_overscan = _e706;
        float _e708 = _group_0_binding_0_fs.HSM_OVERSCAN_RASTER_BLOOM_AMOUNT;
        vec2 _e710 = screen_coord_with_overscan;
        param_54 = _e710;
        float _e712 = _group_0_binding_0_fs.HSM_OVERSCAN_RASTER_BLOOM_MODE;
        param_55 = _e712;
        param_56 = (_e708 / 100.0);
        float _e713 = raster_bloom_avg_lum;
        param_57 = _e713;
        vec2 _e714 = HSM_ApplyRasterBloomOverscan_u0028_vf2_u003b_f1_u003b_f1_u003b_f1_u003b(param_54, param_55, param_56, param_57);
        screen_coord_with_overscan = _e714;
        float _e716 = _group_0_binding_0_fs.HSM_OVERSCAN_RASTER_BLOOM_AMOUNT;
        float _e719 = _group_0_binding_0_fs.HSM_OVERSCAN_RASTER_BLOOM_MODE;
        param_58 = _e719;
        param_59 = (_e716 / 100.0);
        float _e720 = raster_bloom_avg_lum;
        param_60 = _e720;
        float _e721 = HSM_GetRasterBloomScale_u0028_f1_u003b_f1_u003b_f1_u003b(param_58, param_59, param_60);
        vec2 _e722 = screen_scale_with_overscan;
        screen_scale_with_overscan = (_e722 * _e721);
    }
    float _e725 = _group_0_binding_0_fs.HSM_OVERSCAN_AMOUNT;
    float _e728 = _group_0_binding_0_fs.HSM_OVERSCAN_X;
    float _e732 = _group_0_binding_0_fs.HSM_OVERSCAN_AMOUNT;
    float _e735 = _group_0_binding_0_fs.HSM_OVERSCAN_Y;
    vec2 _e738 = screen_coord_1;
    param_61 = _e738;
    param_62 = ((_e725 / 100.0) + (_e728 / 100.0));
    param_63 = ((_e732 / 100.0) + (_e735 / 100.0));
    vec2 _e739 = HSM_ApplyOverscan_u0028_vf2_u003b_f1_u003b_f1_u003b(param_61, param_62, param_63);
    screen_coord_with_overscan = _e739;
    vec2 _e740 = screen_curved_coord_with_overscan_and_mirror;
    return _e740;
}

vec2 HSM_RotateCoordinate_u0028_vf2_u003b_f1_u003b(inout vec2 in_coord_11, inout float rotation) {
    float abs_rotation = 0.0;
    vec2 ctr_coord_3 = vec2(0.0);
    float _e600 = rotation;
    if ((_e600 == 0.0)) {
        vec2 _e602 = in_coord_11;
        return _e602;
    }
    float _e603 = rotation;
    abs_rotation = abs(_e603);
    vec2 _e605 = in_coord_11;
    ctr_coord_3 = (_e605 - vec2(0.5));
    float _e608 = abs_rotation;
    vec2 _e610 = ctr_coord_3;
    float _e612 = abs_rotation;
    float _e614 = abs_rotation;
    float _e617 = ctr_coord_3[1u];
    float _e620 = ctr_coord_3[0u];
    float _e624 = abs_rotation;
    float _e627 = abs_rotation;
    float _e630 = ctr_coord_3[1u];
    float _e632 = ctr_coord_3[0u];
    ctr_coord_3 = (((_e610 * (1.0 - _e608)) + (vec2(-(_e617), _e620) * (clamp(_e612, 0.0, 1.0) * _e614))) + (vec2(_e630, -(_e632)) * (abs(clamp(_e624, -1.0, 0.0)) * _e627)));
    float _e637 = rotation;
    if ((_e637 < 0.0)) {
        vec2 _e639 = ctr_coord_3;
        ctr_coord_3 = (_e639 * -1.0);
    }
    vec2 _e641 = ctr_coord_3;
    return (_e641 + vec2(0.5));
}

vec2 HSM_GetRotatedDerezedSize_u0028_() {
    float _e596 = HSM_ROTATE_CORE_IMAGE;
    vec4 _e599 = _group_0_binding_0_fs.DerezedPassSize;
    float _e602 = HSM_ROTATE_CORE_IMAGE;
    vec4 _e606 = _group_0_binding_0_fs.DerezedPassSize;
    return ((_e599.yx * abs(_e596)) + (_e606.xy * (1.0 - abs(_e602))));
}

vec4 HSM_GetTexSampleFromSampleStartAndSize_u0028_s21_u003b_vf2_u003b_vf2_u003b_vf2_u003b(highp sampler2D in_sampler, inout vec2 in_screen_coord, inout vec2 sample_start_pixel_coord, inout vec2 window_size) {
    vec2 core_prepped_size = vec2(0.0);
    vec2 px_coord = vec2(0.0);
    vec2 sample_coord = vec2(0.0);
    vec2 param_65 = vec2(0.0);
    float param_66 = 0.0;
    vec4 out_color_1 = vec4(0.0);
    vec2 _e607 = HSM_GetRotatedDerezedSize_u0028_();
    core_prepped_size = _e607;
    float _e608 = HSM_DUALSCREEN_MODE;
    if ((_e608 > 0.0)) {
        float _e610 = HSM_FLIP_CORE_VERTICAL;
        if ((_e610 == -1.0)) {
            float _e613 = in_screen_coord[1u];
            in_screen_coord[1u] = (1.0 - _e613);
        }
    }
    vec2 _e616 = SAMPLE_AREA_START_PIXEL_COORD;
    vec2 _e617 = in_screen_coord;
    vec2 _e618 = window_size;
    px_coord = (_e616 + (_e617 * _e618));
    vec2 _e621 = px_coord;
    vec2 _e622 = core_prepped_size;
    sample_coord = (_e621 / _e622);
    vec2 _e624 = sample_coord;
    param_65 = _e624;
    float _e625 = HSM_ROTATE_CORE_IMAGE;
    param_66 = _e625;
    vec2 _e626 = HSM_RotateCoordinate_u0028_vf2_u003b_f1_u003b(param_65, param_66);
    sample_coord = _e626;
    vec2 _e627 = sample_coord;
    vec4 _e628 = texture(in_sampler, vec2(_e627));
    out_color_1 = _e628;
    vec4 _e629 = out_color_1;
    return _e629;
}

vec4 HSM_GetCroppedTexSample_u0028_s21_u003b_vf2_u003b(highp sampler2D in_sampler_1, inout vec2 in_screen_coord_1) {
    vec2 param_68 = vec2(0.0);
    vec2 param_69 = vec2(0.0);
    vec2 param_70 = vec2(0.0);
    vec2 _e602 = in_screen_coord_1;
    param_68 = _e602;
    vec2 _e603 = SAMPLE_AREA_START_PIXEL_COORD;
    param_69 = _e603;
    vec2 _e604 = CROPPED_ROTATED_SIZE;
    param_70 = _e604;
    vec4 _e605 = HSM_GetTexSampleFromSampleStartAndSize_u0028_s21_u003b_vf2_u003b_vf2_u003b_vf2_u003b(in_sampler_1, param_68, param_69, param_70);
    return _e605;
}

float HSM_GetNoScanlineMode_u0028_() {
    float scan_res = 0.0;
    bool phi_2292_ = false;
    bool phi_2306_ = false;
    bool phi_2307_ = false;
    float _e597 = USE_VERTICAL_SCANLINES;
    float _e600 = CROPPED_ROTATED_SIZE_WITH_RES_MULT[1u];
    float _e602 = USE_VERTICAL_SCANLINES;
    float _e604 = CROPPED_ROTATED_SIZE_WITH_RES_MULT[0u];
    scan_res = (((1.0 - _e597) * _e600) + (_e602 * _e604));
    float _e608 = _group_0_binding_0_fs.no_scanlines;
    bool _e609 = (_e608 > 0.5);
    phi_2292_ = _e609;
    if (!(_e609)) {
        bool _e611 = HSM_GetUseFakeScanlines_u0028_();
        phi_2292_ = _e611;
    }
    bool _e613 = phi_2292_;
    phi_2307_ = _e613;
    if (!(_e613)) {
        float _e616 = _group_0_binding_0_fs.HSM_INTERLACE_MODE;
        bool _e617 = (_e616 < 0.0);
        phi_2306_ = _e617;
        if (_e617) {
            float _e619 = _group_0_binding_0_fs.HSM_INTERLACE_TRIGGER_RES;
            float _e620 = scan_res;
            phi_2306_ = (_e619 <= _e620);
        }
        bool _e623 = phi_2306_;
        phi_2307_ = _e623;
    }
    bool _e625 = phi_2307_;
    return float((_e625 ? 1 : 0));
}

vec2 HSM_GetCoordWithPositionOffset_u0028_vf2_u003b_vf2_u003b(inout vec2 in_coord_12, inout vec2 position_offset) {
    vec2 _e598 = in_coord_12;
    vec2 _e599 = position_offset;
    return (_e598 - _e599);
}

vec2 HSM_GetVTexCoordWithArgs_u0028_vf2_u003b_vf2_u003b_vf2_u003b(inout vec2 in_coord_13, inout vec2 in_scale_1, inout vec2 position_offset_1) {
    vec2 param_71 = vec2(0.0);
    vec2 param_72 = vec2(0.0);
    vec2 param_73 = vec2(0.0);
    vec2 param_74 = vec2(0.0);
    vec2 _e603 = in_coord_13;
    param_71 = _e603;
    vec2 _e604 = position_offset_1;
    param_72 = _e604;
    vec2 _e605 = HSM_GetCoordWithPositionOffset_u0028_vf2_u003b_vf2_u003b(param_71, param_72);
    param_73 = _e605;
    vec2 _e606 = in_scale_1;
    param_74 = _e606;
    vec2 _e607 = HSM_GetInverseScaledCoord_u0028_vf2_u003b_vf2_u003b(param_73, param_74);
    return _e607;
}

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
    float _e605 = num_columns;
    range_width = (1.0 / _e605);
    float _e607 = num_rows;
    range_height = (1.0 / _e607);
    float _e609 = row_index;
    zero_based_row_index = (_e609 - 1.0);
    float _e611 = column_index;
    zero_based_column_index = (_e611 - 1.0);
    out_sample_range = vec4(0.0, 0.0, 0.0, 0.0);
    float _e613 = zero_based_column_index;
    float _e614 = range_width;
    out_sample_range[0u] = (_e613 * _e614);
    float _e617 = zero_based_row_index;
    float _e618 = range_height;
    out_sample_range[1u] = (_e617 * _e618);
    float _e622 = out_sample_range[0u];
    float _e623 = range_width;
    out_sample_range[2u] = (_e622 + _e623);
    float _e627 = out_sample_range[1u];
    float _e628 = range_height;
    out_sample_range[3u] = (_e627 + _e628);
    vec4 _e631 = out_sample_range;
    return _e631;
}

vec2 HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(inout float column_index_1, inout float row_index_1) {
    float num_rows_1 = 0.0;
    float num_columns_1 = 0.0;
    float range_width_1 = 0.0;
    float range_height_1 = 0.0;
    vec4 sample_range = vec4(0.0);
    float param_75 = 0.0;
    float param_76 = 0.0;
    num_rows_1 = 8.0;
    num_columns_1 = 8.0;
    float _e605 = num_columns_1;
    range_width_1 = (1.0 / _e605);
    float _e607 = num_rows_1;
    range_height_1 = (1.0 / _e607);
    float _e609 = column_index_1;
    param_75 = _e609;
    float _e610 = row_index_1;
    param_76 = _e610;
    vec4 _e611 = HSM_GetCacheSampleRange_u0028_f1_u003b_f1_u003b(param_75, param_76);
    sample_range = _e611;
    float _e613 = sample_range[0u];
    float _e614 = range_width_1;
    float _e618 = sample_range[1u];
    float _e619 = range_height_1;
    return vec2((_e613 + (_e614 / 2.0)), (_e618 + (_e619 / 2.0)));
}

float HSM_GetScreenIndex_u0028_vf2_u003b(inout vec2 viewport_coord) {
    float out_index = 0.0;
    float output_aspect = 0.0;
    out_index = 1.0;
    float _e601 = _group_0_binding_0_fs.FinalViewportSize[0u];
    float _e604 = _group_0_binding_0_fs.FinalViewportSize[1u];
    output_aspect = (_e601 / _e604);
    float _e606 = HSM_DUALSCREEN_MODE;
    if ((_e606 == 0.0)) {
        out_index = 1.0;
    }
    float _e608 = HSM_DUALSCREEN_MODE;
    if ((_e608 == 1.0)) {
        float _e611 = viewport_coord[1u];
        float _e612 = HSM_DUALSCREEN_VIEWPORT_SPLIT_LOCATION;
        float _e613 = output_aspect;
        out_index = float(((_e611 < (0.5 + (_e612 / _e613))) ? 1 : 2));
    }
    float _e619 = HSM_DUALSCREEN_MODE;
    if ((_e619 == 2.0)) {
        float _e622 = viewport_coord[0u];
        float _e623 = HSM_DUALSCREEN_VIEWPORT_SPLIT_LOCATION;
        float _e624 = output_aspect;
        out_index = float(((_e622 < (0.5 + (_e623 / _e624))) ? 1 : 2));
    }
    float _e630 = out_index;
    return _e630;
}

vec2 HSM_GetViewportCoordWithFlip_u0028_vf2_u003b(inout vec2 viewport_coord_1) {
    vec2 out_coord_1 = vec2(0.0);
    vec2 _e598 = viewport_coord_1;
    out_coord_1 = _e598;
    float _e599 = HSM_FLIP_VIEWPORT_VERTICAL;
    if ((_e599 == -1.0)) {
        float _e602 = out_coord_1[1u];
        out_coord_1[1u] = (1.0 - _e602);
    }
    float _e605 = HSM_FLIP_VIEWPORT_HORIZONTAL;
    if ((_e605 == -1.0)) {
        float _e608 = out_coord_1[0u];
        out_coord_1[0u] = (1.0 - _e608);
    }
    vec2 _e611 = out_coord_1;
    return _e611;
}

vec2 HSM_GetViewportCoordWithZoomAndPan_u0028_vf2_u003b(inout vec2 viewport_coord_2) {
    vec2 out_coord_2 = vec2(0.0);
    vec2 param_77 = vec2(0.0);
    vec2 _e599 = viewport_coord_2;
    param_77 = _e599;
    vec2 _e600 = HSM_GetViewportCoordWithFlip_u0028_vf2_u003b(param_77);
    out_coord_2 = _e600;
    vec2 _e601 = out_coord_2;
    float _e604 = HSM_VIEWPORT_ZOOM;
    out_coord_2 = (((_e601 - vec2(0.5)) / vec2(_e604)) + vec2(0.5));
    float _e609 = HSM_VIEWPORT_POSITION_X;
    float _e611 = out_coord_2[0u];
    out_coord_2[0u] = (_e611 + _e609);
    float _e614 = HSM_VIEWPORT_POSITION_Y;
    float _e616 = out_coord_2[1u];
    out_coord_2[1u] = (_e616 - _e614);
    vec2 _e619 = out_coord_2;
    return _e619;
}

vec4 HSM_UpdateGlobalScreenValuesFromCache_u0028_s21_u003b_vf2_u003b(highp sampler2D in_cache_pass, inout vec2 vTexCoord_1) {
    float output_aspect_1 = 0.0;
    vec2 flipped_viewport_coord = vec2(0.0);
    vec2 param_79 = vec2(0.0);
    vec2 param_80 = vec2(0.0);
    vec2 sample_coord_1 = vec2(0.0);
    vec4 texture_sample = vec4(0.0);
    float param_81 = 0.0;
    float param_82 = 0.0;
    float res_mult_size_sum = 0.0;
    float res_mult_size2_sum = 0.0;
    float param_83 = 0.0;
    float param_84 = 0.0;
    float param_85 = 0.0;
    float param_86 = 0.0;
    float param_87 = 0.0;
    float param_88 = 0.0;
    float param_89 = 0.0;
    float param_90 = 0.0;
    float param_91 = 0.0;
    float param_92 = 0.0;
    float param_93 = 0.0;
    float param_94 = 0.0;
    float param_95 = 0.0;
    float param_96 = 0.0;
    float param_97 = 0.0;
    float param_98 = 0.0;
    float param_99 = 0.0;
    float param_100 = 0.0;
    float param_101 = 0.0;
    float param_102 = 0.0;
    float param_103 = 0.0;
    float param_104 = 0.0;
    float param_105 = 0.0;
    float param_106 = 0.0;
    float param_107 = 0.0;
    float param_108 = 0.0;
    float param_109 = 0.0;
    float param_110 = 0.0;
    float param_111 = 0.0;
    float param_112 = 0.0;
    float param_113 = 0.0;
    float param_114 = 0.0;
    float param_115 = 0.0;
    float param_116 = 0.0;
    float param_117 = 0.0;
    float param_118 = 0.0;
    float param_119 = 0.0;
    float param_120 = 0.0;
    float param_121 = 0.0;
    float param_122 = 0.0;
    float param_123 = 0.0;
    float param_124 = 0.0;
    float param_125 = 0.0;
    float param_126 = 0.0;
    vec2 param_127 = vec2(0.0);
    vec2 param_128 = vec2(0.0);
    vec2 param_129 = vec2(0.0);
    vec2 param_130 = vec2(0.0);
    vec2 param_131 = vec2(0.0);
    vec2 param_132 = vec2(0.0);
    vec2 param_133 = vec2(0.0);
    vec2 param_134 = vec2(0.0);
    vec2 param_135 = vec2(0.0);
    float _e664 = _group_0_binding_0_fs.FinalViewportSize[0u];
    float _e667 = _group_0_binding_0_fs.FinalViewportSize[1u];
    output_aspect_1 = (_e664 / _e667);
    vec2 _e669 = vTexCoord_1;
    param_79 = _e669;
    vec2 _e670 = HSM_GetViewportCoordWithZoomAndPan_u0028_vf2_u003b(param_79);
    flipped_viewport_coord = _e670;
    vec2 _e671 = flipped_viewport_coord;
    param_80 = _e671;
    float _e672 = HSM_GetScreenIndex_u0028_vf2_u003b(param_80);
    SCREEN_INDEX = _e672;
    sample_coord_1 = vec2(0.0, 0.0);
    texture_sample = vec4(0.0, 0.0, 0.0, 0.0);
    param_81 = 1.0;
    param_82 = 1.0;
    vec2 _e673 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_81, param_82);
    sample_coord_1 = _e673;
    vec2 _e674 = sample_coord_1;
    vec4 _e675 = texture(in_cache_pass, vec2(_e674));
    texture_sample = _e675;
    float _e677 = texture_sample[3u];
    AVERAGE_LUMA = _e677;
    float _e679 = texture_sample[0u];
    SAMPLING_SCANLINE_DIR_MULT = _e679;
    float _e681 = texture_sample[1u];
    SAMPLING_OPPOSITE_DIR_MULT = _e681;
    res_mult_size_sum = 0.0;
    res_mult_size2_sum = 0.0;
    float _e682 = SCREEN_INDEX;
    if ((_e682 == 1.0)) {
        param_83 = 2.0;
        param_84 = 1.0;
        vec2 _e684 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_83, param_84);
        sample_coord_1 = _e684;
        vec2 _e685 = sample_coord_1;
        vec4 _e686 = texture(in_cache_pass, vec2(_e685));
        texture_sample = _e686;
        float _e688 = texture_sample[0u];
        SCREEN_ASPECT = _e688;
        vec4 _e689 = texture_sample;
        SCREEN_SCALE = _e689.zw;
        param_85 = 3.0;
        param_86 = 1.0;
        vec2 _e691 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_85, param_86);
        sample_coord_1 = _e691;
        vec2 _e692 = sample_coord_1;
        vec4 _e693 = texture(in_cache_pass, vec2(_e692));
        texture_sample = _e693;
        vec4 _e694 = texture_sample;
        TUBE_SCALE = _e694.xy;
        vec4 _e696 = texture_sample;
        SCREEN_POS_OFFSET = _e696.zw;
        param_87 = 3.0;
        param_88 = 4.0;
        vec2 _e698 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_87, param_88);
        sample_coord_1 = _e698;
        vec2 _e699 = sample_coord_1;
        vec4 _e700 = texture(in_cache_pass, vec2(_e699));
        texture_sample = _e700;
        vec4 _e701 = texture_sample;
        TUBE_DIFFUSE_SCALE = _e701.xy;
        float _e704 = TUBE_DIFFUSE_SCALE[0u];
        float _e706 = TUBE_DIFFUSE_SCALE[1u];
        float _e708 = output_aspect_1;
        TUBE_DIFFUSE_ASPECT = ((_e704 / _e706) * _e708);
        param_89 = 4.0;
        param_90 = 1.0;
        vec2 _e710 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_89, param_90);
        sample_coord_1 = _e710;
        vec2 _e711 = sample_coord_1;
        vec4 _e712 = texture(in_cache_pass, vec2(_e711));
        texture_sample = _e712;
        vec4 _e713 = texture_sample;
        CROPPED_ROTATED_SIZE_WITH_RES_MULT = _e713.xy;
        float _e716 = CROPPED_ROTATED_SIZE_WITH_RES_MULT[0u];
        float _e718 = CROPPED_ROTATED_SIZE_WITH_RES_MULT[1u];
        res_mult_size_sum = (_e716 + _e718);
        vec4 _e720 = texture_sample;
        ROTATED_CORE_PREPPED_SIZE = _e720.zw;
        param_91 = 1.0;
        param_92 = 2.0;
        vec2 _e722 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_91, param_92);
        sample_coord_1 = _e722;
        vec2 _e723 = sample_coord_1;
        vec4 _e724 = texture(in_cache_pass, vec2(_e723));
        texture_sample = _e724;
        vec4 _e725 = texture_sample;
        CROPPED_ROTATED_SIZE = _e725.xy;
        vec4 _e727 = texture_sample;
        SAMPLE_AREA_START_PIXEL_COORD = _e727.zw;
        param_93 = 4.0;
        param_94 = 4.0;
        vec2 _e729 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_93, param_94);
        sample_coord_1 = _e729;
        vec2 _e730 = sample_coord_1;
        vec4 _e731 = texture(in_cache_pass, vec2(_e730));
        texture_sample = _e731;
        vec4 _e732 = texture_sample;
        SCREEN_SIZE = _e732.xy;
    }
    float _e734 = SCREEN_INDEX;
    if ((_e734 == 2.0)) {
        param_95 = 2.0;
        param_96 = 2.0;
        vec2 _e736 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_95, param_96);
        sample_coord_1 = _e736;
        vec2 _e737 = sample_coord_1;
        vec4 _e738 = texture(in_cache_pass, vec2(_e737));
        texture_sample = _e738;
        float _e740 = texture_sample[0u];
        SCREEN_ASPECT = _e740;
        vec4 _e741 = texture_sample;
        SCREEN_SCALE = _e741.yz;
        param_97 = 3.0;
        param_98 = 2.0;
        vec2 _e743 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_97, param_98);
        sample_coord_1 = _e743;
        vec2 _e744 = sample_coord_1;
        vec4 _e745 = texture(in_cache_pass, vec2(_e744));
        texture_sample = _e745;
        vec4 _e746 = texture_sample;
        TUBE_SCALE = _e746.xy;
        vec4 _e748 = texture_sample;
        SCREEN_POS_OFFSET = _e748.zw;
        param_99 = 3.0;
        param_100 = 4.0;
        vec2 _e750 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_99, param_100);
        sample_coord_1 = _e750;
        vec2 _e751 = sample_coord_1;
        vec4 _e752 = texture(in_cache_pass, vec2(_e751));
        texture_sample = _e752;
        vec4 _e753 = texture_sample;
        TUBE_DIFFUSE_SCALE = _e753.zw;
        float _e756 = TUBE_DIFFUSE_SCALE[0u];
        float _e758 = TUBE_DIFFUSE_SCALE[1u];
        float _e760 = output_aspect_1;
        TUBE_DIFFUSE_ASPECT = ((_e756 / _e758) * _e760);
        param_101 = 4.0;
        param_102 = 2.0;
        vec2 _e762 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_101, param_102);
        sample_coord_1 = _e762;
        vec2 _e763 = sample_coord_1;
        vec4 _e764 = texture(in_cache_pass, vec2(_e763));
        texture_sample = _e764;
        vec4 _e765 = texture_sample;
        CROPPED_ROTATED_SIZE_WITH_RES_MULT = _e765.xy;
        float _e768 = CROPPED_ROTATED_SIZE_WITH_RES_MULT[0u];
        float _e770 = CROPPED_ROTATED_SIZE_WITH_RES_MULT[1u];
        res_mult_size2_sum = (_e768 + _e770);
        param_103 = 1.0;
        param_104 = 3.0;
        vec2 _e772 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_103, param_104);
        sample_coord_1 = _e772;
        vec2 _e773 = sample_coord_1;
        vec4 _e774 = texture(in_cache_pass, vec2(_e773));
        texture_sample = _e774;
        vec4 _e775 = texture_sample;
        CROPPED_ROTATED_SIZE = _e775.xy;
        vec4 _e777 = texture_sample;
        SAMPLE_AREA_START_PIXEL_COORD = _e777.zw;
        param_105 = 4.0;
        param_106 = 4.0;
        vec2 _e779 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_105, param_106);
        sample_coord_1 = _e779;
        vec2 _e780 = sample_coord_1;
        vec4 _e781 = texture(in_cache_pass, vec2(_e780));
        texture_sample = _e781;
        vec4 _e782 = texture_sample;
        SCREEN_SIZE = _e782.zw;
    }
    param_107 = 3.0;
    param_108 = 1.0;
    vec2 _e784 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_107, param_108);
    sample_coord_1 = _e784;
    vec2 _e785 = sample_coord_1;
    vec4 _e786 = texture(in_cache_pass, vec2(_e785));
    texture_sample = _e786;
    vec4 _e787 = texture_sample;
    SCREEN_POS_OFFSET_1ST_SCREEN = _e787.zw;
    param_109 = 3.0;
    param_110 = 4.0;
    vec2 _e789 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_109, param_110);
    sample_coord_1 = _e789;
    vec2 _e790 = sample_coord_1;
    vec4 _e791 = texture(in_cache_pass, vec2(_e790));
    texture_sample = _e791;
    vec4 _e792 = texture_sample;
    TUBE_DIFFUSE_SCALE_1ST_SCREEN = _e792.xy;
    param_111 = 3.0;
    param_112 = 2.0;
    vec2 _e794 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_111, param_112);
    sample_coord_1 = _e794;
    vec2 _e795 = sample_coord_1;
    vec4 _e796 = texture(in_cache_pass, vec2(_e795));
    texture_sample = _e796;
    vec4 _e797 = texture_sample;
    SCREEN_POS_OFFSET_2ND_SCREEN = _e797.zw;
    param_113 = 3.0;
    param_114 = 4.0;
    vec2 _e799 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_113, param_114);
    sample_coord_1 = _e799;
    vec2 _e800 = sample_coord_1;
    vec4 _e801 = texture(in_cache_pass, vec2(_e800));
    texture_sample = _e801;
    vec4 _e802 = texture_sample;
    TUBE_DIFFUSE_SCALE_2ND_SCREEN = _e802.zw;
    param_115 = 2.0;
    param_116 = 3.0;
    vec2 _e804 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_115, param_116);
    sample_coord_1 = _e804;
    vec2 _e805 = sample_coord_1;
    vec4 _e806 = texture(in_cache_pass, vec2(_e805));
    texture_sample = _e806;
    vec4 _e807 = texture_sample;
    CORE_SIZE = _e807.xy;
    vec4 _e809 = texture_sample;
    ROTATED_CORE_ORIGINAL_SIZE = _e809.zw;
    param_117 = 3.0;
    param_118 = 3.0;
    vec2 _e811 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_117, param_118);
    sample_coord_1 = _e811;
    vec2 _e812 = sample_coord_1;
    vec4 _e813 = texture(in_cache_pass, vec2(_e812));
    texture_sample = _e813;
    vec4 _e814 = texture_sample;
    VIEWPORT_SCALE = _e814.xy;
    vec4 _e816 = texture_sample;
    VIEWPORT_POS = _e816.zw;
    param_119 = 4.0;
    param_120 = 3.0;
    vec2 _e818 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_119, param_120);
    sample_coord_1 = _e818;
    vec2 _e819 = sample_coord_1;
    vec4 _e820 = texture(in_cache_pass, vec2(_e819));
    texture_sample = _e820;
    vec4 _e821 = texture_sample;
    SCREEN_SCALE_2ND_SCREEN = _e821.xy;
    vec4 _e823 = texture_sample;
    SCREEN_POS_OFFSET_2ND_SCREEN = _e823.zw;
    param_121 = 1.0;
    param_122 = 4.0;
    vec2 _e825 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_121, param_122);
    sample_coord_1 = _e825;
    vec2 _e826 = sample_coord_1;
    vec4 _e827 = texture(in_cache_pass, vec2(_e826));
    texture_sample = _e827;
    float _e829 = texture_sample[1u];
    CURRENT_FRAME_FROM_CACHE_INFO = _e829;
    vec4 _e830 = texture_sample;
    ROTATED_DEREZED_SIZE = _e830.zw;
    param_123 = 2.0;
    param_124 = 4.0;
    vec2 _e832 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_123, param_124);
    sample_coord_1 = _e832;
    vec2 _e833 = sample_coord_1;
    vec4 _e834 = texture(in_cache_pass, vec2(_e833));
    texture_sample = _e834;
    float _e836 = texture_sample[0u];
    NEGATIVE_CROP_EXPAND_MULTIPLIER = _e836;
    float _e838 = texture_sample[1u];
    MAX_NEGATIVE_CROP = _e838;
    float _e840 = texture_sample[2u];
    USE_VERTICAL_SCANLINES = _e840;
    param_125 = 8.0;
    param_126 = 8.0;
    vec2 _e841 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_125, param_126);
    sample_coord_1 = _e841;
    vec2 _e842 = sample_coord_1;
    vec4 _e843 = texture(in_cache_pass, vec2(_e842));
    texture_sample = _e843;
    float _e845 = texture_sample[0u];
    CACHE_INFO_CHANGED = ((_e845 > 0.5) ? true : false);
    vec2 _e848 = SCREEN_SCALE;
    float _e849 = HSM_VIEWPORT_ZOOM;
    SCREEN_SCALE_WITH_ZOOM = (_e848 * _e849);
    vec2 _e851 = flipped_viewport_coord;
    param_127 = _e851;
    vec2 _e852 = SCREEN_SCALE;
    param_128 = _e852;
    vec2 _e853 = SCREEN_POS_OFFSET;
    param_129 = _e853;
    vec2 _e854 = HSM_GetVTexCoordWithArgs_u0028_vf2_u003b_vf2_u003b_vf2_u003b(param_127, param_128, param_129);
    SCREEN_COORD = _e854;
    vec2 _e855 = flipped_viewport_coord;
    param_130 = _e855;
    vec2 _e856 = TUBE_DIFFUSE_SCALE;
    param_131 = _e856;
    vec2 _e857 = SCREEN_POS_OFFSET;
    param_132 = _e857;
    vec2 _e858 = HSM_GetVTexCoordWithArgs_u0028_vf2_u003b_vf2_u003b_vf2_u003b(param_130, param_131, param_132);
    TUBE_DIFFUSE_COORD = _e858;
    vec2 _e859 = SCREEN_POS_OFFSET_1ST_SCREEN;
    vec2 _e860 = SCREEN_POS_OFFSET_2ND_SCREEN;
    vec2 _e864 = flipped_viewport_coord;
    param_133 = _e864;
    vec2 _e865 = TUBE_DIFFUSE_SCALE_1ST_SCREEN;
    param_134 = _e865;
    param_135 = ((_e859 + _e860) / vec2(2.0));
    vec2 _e866 = HSM_GetVTexCoordWithArgs_u0028_vf2_u003b_vf2_u003b_vf2_u003b(param_133, param_134, param_135);
    TUBE_DIFFUSE_COORD_MIXED_POS = _e866;
    return vec4(0.0, 0.0, 0.0, 0.0);
}

void main_1() {
    float local_8 = 0.0;
    vec2 viewportCoordTransformed = vec2(0.0);
    vec2 param_136 = vec2(0.0);
    vec2 param_137 = vec2(0.0);
    vec2 cache_bounds_coord = vec2(0.0);
    vec2 param_138 = vec2(0.0);
    float TATE = 0.0;
    vec2 prescalex = vec2(0.0);
    vec4 SourceSize = vec4(0.0);
    float no_scanlines = 0.0;
    float gamma_in = 0.0;
    vec2 param_139 = vec2(0.0);
    float intera = 0.0;
    vec2 param_140 = vec2(0.0);
    bool hscan = false;
    bool interb = false;
    bool vgascan = false;
    float SourceY = 0.0;
    float hsm_intres = 0.0;
    float sy = 0.0;
    float raster_bloom_avg_lum_1 = 0.0;
    vec2 screen_curved_coord_1 = vec2(0.0);
    vec2 screen_curved_coord_with_overscan_1 = vec2(0.0);
    vec2 screen_coord_with_overscan_1 = vec2(0.0);
    vec2 screen_scale_with_overscan_1 = vec2(0.0);
    vec2 screen_curved_coord_with_overscan_and_mirror_1 = vec2(0.0);
    vec2 param_141 = vec2(0.0);
    vec2 param_142 = vec2(0.0);
    float param_143 = 0.0;
    vec2 param_144 = vec2(0.0);
    vec2 param_145 = vec2(0.0);
    vec2 param_146 = vec2(0.0);
    vec2 param_147 = vec2(0.0);
    vec2 pos = vec2(0.0);
    bool smarte = false;
    vec2 coffset = vec2(0.0);
    vec2 ps = vec2(0.0);
    vec2 OGL2Pos = vec2(0.0);
    vec2 fp = vec2(0.0);
    vec2 dx = vec2(0.0);
    vec2 dy = vec2(0.0);
    vec2 x2_ = vec2(0.0);
    vec2 y2_ = vec2(0.0);
    vec2 offx = vec2(0.0);
    vec2 off2_ = vec2(0.0);
    vec2 offy = vec2(0.0);
    float fpx = 0.0;
    float f = 0.0;
    float local_9 = 0.0;
    vec2 pC4_ = vec2(0.0);
    float zero = 0.0;
    float sharp1_ = 0.0;
    float idiv = 0.0;
    float fdivider = 0.0;
    float wl3_ = 0.0;
    float wl2_ = 0.0;
    float wl1_ = 0.0;
    float wr1_ = 0.0;
    float wr2_ = 0.0;
    float wr3_ = 0.0;
    float fp1_ = 0.0;
    float twl3_ = 0.0;
    float twl2_ = 0.0;
    float twl1_ = 0.0;
    float twr1_ = 0.0;
    float twr2_ = 0.0;
    float twr3_ = 0.0;
    bool sharp = false;
    vec3 c1_ = vec3(0.0);
    vec2 param_148 = vec2(0.0);
    vec3 c2_ = vec3(0.0);
    vec2 param_149 = vec2(0.0);
    vec3 l3_ = vec3(0.0);
    vec2 param_150 = vec2(0.0);
    vec3 l2_ = vec3(0.0);
    vec2 param_151 = vec2(0.0);
    vec3 l1_ = vec3(0.0);
    vec2 param_152 = vec2(0.0);
    vec3 r1_ = vec3(0.0);
    vec2 param_153 = vec2(0.0);
    vec3 r2_ = vec3(0.0);
    vec2 param_154 = vec2(0.0);
    vec3 r3_ = vec3(0.0);
    vec2 param_155 = vec2(0.0);
    vec3 colmin = vec3(0.0);
    vec3 colmax = vec3(0.0);
    float pc = 0.0;
    float pl = 0.0;
    float pr = 0.0;
    vec3 color1_ = vec3(0.0);
    float ts = 0.0;
    vec3 luma = vec3(0.0);
    float lm2_ = 0.0;
    float lm1_ = 0.0;
    float rm1_ = 0.0;
    float rm2_ = 0.0;
    float swl2_ = 0.0;
    float swl1_ = 0.0;
    float swr1_ = 0.0;
    float swr2_ = 0.0;
    float fscolor1_ = 0.0;
    vec3 scolor1_ = vec3(0.0);
    vec2 param_156 = vec2(0.0);
    vec2 param_157 = vec2(0.0);
    vec2 param_158 = vec2(0.0);
    vec2 param_159 = vec2(0.0);
    vec2 param_160 = vec2(0.0);
    vec2 param_161 = vec2(0.0);
    float pc_1 = 0.0;
    float pl_1 = 0.0;
    float pr_1 = 0.0;
    vec3 color2_ = vec3(0.0);
    float fscolor2_ = 0.0;
    vec3 scolor2_ = vec3(0.0);
    vec3 ctmp = vec3(0.0);
    float w3_ = 0.0;
    vec3 color_3 = vec3(0.0);
    vec3 one = vec3(0.0);
    float ssub = 0.0;
    float shape1_ = 0.0;
    float shape2_ = 0.0;
    float wt1_ = 0.0;
    float param_162 = 0.0;
    float wt2_ = 0.0;
    float param_163 = 0.0;
    vec3 color00_ = vec3(0.0);
    vec3 scolor0_ = vec3(0.0);
    vec3 sctmp = vec3(0.0);
    vec3 cref1_ = vec3(0.0);
    float creff1_ = 0.0;
    vec3 cref2_ = vec3(0.0);
    float creff2_ = 0.0;
    float f1_ = 0.0;
    float f2_ = 0.0;
    float mc1_ = 0.0;
    float mc2_ = 0.0;
    vec3 w1_ = vec3(0.0);
    float param_164 = 0.0;
    float param_165 = 0.0;
    float param_166 = 0.0;
    vec3 param_167 = vec3(0.0);
    vec3 w2_ = vec3(0.0);
    float param_168 = 0.0;
    float param_169 = 0.0;
    float param_170 = 0.0;
    vec3 param_171 = vec3(0.0);
    float param_172 = 0.0;
    float param_173 = 0.0;
    float param_174 = 0.0;
    vec3 param_175 = vec3(0.0);
    float param_176 = 0.0;
    float param_177 = 0.0;
    float param_178 = 0.0;
    vec3 param_179 = vec3(0.0);
    float param_180 = 0.0;
    float param_181 = 0.0;
    float param_182 = 0.0;
    vec3 param_183 = vec3(0.0);
    float param_184 = 0.0;
    float param_185 = 0.0;
    float param_186 = 0.0;
    vec3 param_187 = vec3(0.0);
    vec3 w3_1 = vec3(0.0);
    float wf1_ = 0.0;
    float sat_3 = 0.0;
    vec3 param_188 = vec3(0.0);
    float param_189 = 0.0;
    vec3 param_190 = vec3(0.0);
    float param_191 = 0.0;
    vec3 param_192 = vec3(0.0);
    vec3 param_193 = vec3(0.0);
    vec3 param_194 = vec3(0.0);
    float colmx = 0.0;
    vec2 tube_curved_coord_1 = vec2(0.0);
    vec2 param_195 = vec2(0.0);
    float param_196 = 0.0;
    vec2 param_197 = vec2(0.0);
    vec2 param_198 = vec2(0.0);
    float param_199 = 0.0;
    float param_200 = 0.0;
    vec4 param_201 = vec4(0.0);
    vec2 param_202 = vec2(0.0);
    vec2 param_203 = vec2(0.0);
    vec2 param_204 = vec2(0.0);
    vec2 param_205 = vec2(0.0);
    float param_206 = 0.0;
    bool phi_3235_ = false;
    bool phi_3264_ = false;
    bool phi_3272_ = false;
    bool phi_3858_ = false;
    bool phi_3892_ = false;
    bool phi_3900_ = false;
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
    float _e783 = _group_0_binding_0_fs.HSM_RESOLUTION_DEBUG_ON;
    HSM_RESOLUTION_DEBUG_ON = _e783;
    float _e785 = _group_0_binding_0_fs.HSM_GLOBAL_GRAPHICS_BRIGHTNESS;
    HSM_GLOBAL_GRAPHICS_BRIGHTNESS = (_e785 / 100.0);
    float _e788 = _group_0_binding_0_fs.HSM_STATIC_LAYERS_GAMMA;
    HSM_STATIC_LAYERS_GAMMA = _e788;
    float _e790 = _group_0_binding_0_fs.HSM_AMBIENT_LIGHTING_OPACITY;
    HSM_AMBIENT_LIGHTING_OPACITY = (_e790 / 100.0);
    float _e793 = _group_0_binding_0_fs.HSM_AMBIENT1_OPACITY;
    float _e796 = _group_0_binding_0_fs.HSM_AMBIENT_LIGHTING_OPACITY;
    HSM_AMBIENT1_OPACITY = (((_e793 / 100.0) * _e796) / 100.0);
    float _e800 = _group_0_binding_0_fs.HSM_AMBIENT2_OPACITY;
    float _e803 = _group_0_binding_0_fs.HSM_AMBIENT_LIGHTING_OPACITY;
    HSM_AMBIENT2_OPACITY = (((_e800 / 100.0) * _e803) / 100.0);
    float _e807 = _group_0_binding_0_fs.HSM_AMBIENT_LIGHTING_SWAP_IMAGE_MODE;
    HSM_AMBIENT_LIGHTING_SWAP_IMAGE_MODE = _e807;
    float _e809 = _group_0_binding_0_fs.HSM_SINDEN_BORDER_ON;
    HSM_SINDEN_BORDER_ON = _e809;
    float _e811 = _group_0_binding_0_fs.HSM_SINDEN_BORDER_BRIGHTNESS;
    HSM_SINDEN_BORDER_BRIGHTNESS = (_e811 / 100.0);
    float _e814 = _group_0_binding_0_fs.HSM_SINDEN_BORDER_THICKNESS;
    HSM_SINDEN_BORDER_THICKNESS = (_e814 / 100.0);
    float _e817 = _group_0_binding_0_fs.HSM_SINDEN_BORDER_EMPTY_TUBE_COMPENSATION;
    HSM_SINDEN_BORDER_EMPTY_TUBE_COMPENSATION = _e817;
    float _e819 = _group_0_binding_0_fs.HSM_VIEWPORT_ZOOM;
    HSM_VIEWPORT_ZOOM = (_e819 / 100.0);
    float _e822 = _group_0_binding_0_fs.HSM_VIEWPORT_ZOOM_MASK;
    HSM_VIEWPORT_ZOOM_MASK = _e822;
    float _e824 = _group_0_binding_0_fs.HSM_VIEWPORT_POSITION_X;
    HSM_VIEWPORT_POSITION_X = ((-1.0 * _e824) / 1000.0);
    float _e828 = _group_0_binding_0_fs.HSM_VIEWPORT_POSITION_Y;
    HSM_VIEWPORT_POSITION_Y = ((-1.0 * _e828) / 1000.0);
    float _e832 = _group_0_binding_0_fs.HSM_FLIP_VIEWPORT_VERTICAL;
    HSM_FLIP_VIEWPORT_VERTICAL = -(((_e832 * 2.0) - 1.0));
    float _e837 = _group_0_binding_0_fs.HSM_FLIP_VIEWPORT_HORIZONTAL;
    HSM_FLIP_VIEWPORT_HORIZONTAL = -(((_e837 * 2.0) - 1.0));
    float _e842 = _group_0_binding_0_fs.HSM_FLIP_CORE_VERTICAL;
    HSM_FLIP_CORE_VERTICAL = -(((_e842 * 2.0) - 1.0));
    float _e847 = _group_0_binding_0_fs.HSM_FLIP_CORE_HORIZONTAL;
    HSM_FLIP_CORE_HORIZONTAL = -(((_e847 * 2.0) - 1.0));
    float _e852 = _group_0_binding_0_fs.HSM_ROTATE_CORE_IMAGE;
    HSM_ROTATE_CORE_IMAGE = _e852;
    float _e854 = _group_0_binding_0_fs.HSM_ASPECT_RATIO_ORIENTATION;
    HSM_ASPECT_RATIO_ORIENTATION = _e854;
    float _e856 = _group_0_binding_0_fs.HSM_ASPECT_RATIO_MODE;
    HSM_ASPECT_RATIO_MODE = _e856;
    float _e858 = _group_0_binding_0_fs.HSM_ASPECT_RATIO_EXPLICIT;
    HSM_ASPECT_RATIO_EXPLICIT = _e858;
    float _e860 = _group_0_binding_0_fs.HSM_VERTICAL_PRESET;
    HSM_VERTICAL_PRESET = _e860;
    float _e862 = _group_0_binding_0_fs.HSM_INT_SCALE_MAX_HEIGHT;
    HSM_INT_SCALE_MAX_HEIGHT = (_e862 / 100.0);
    float _e865 = _group_0_binding_0_fs.HSM_NON_INTEGER_SCALE;
    HSM_NON_INTEGER_SCALE = (_e865 / 100.0);
    float _e868 = _group_0_binding_0_fs.HSM_USE_PHYSICAL_SIZE_FOR_NON_INTEGER;
    HSM_USE_PHYSICAL_SIZE_FOR_NON_INTEGER = _e868;
    float _e870 = _group_0_binding_0_fs.HSM_PHYSICAL_MONITOR_ASPECT_RATIO;
    HSM_PHYSICAL_MONITOR_ASPECT_RATIO = _e870;
    float _e872 = _group_0_binding_0_fs.HSM_PHYSICAL_MONITOR_DIAGONAL_SIZE;
    HSM_PHYSICAL_MONITOR_DIAGONAL_SIZE = _e872;
    float _e874 = _group_0_binding_0_fs.HSM_PHYSICAL_SIM_TUBE_DIAGONAL_SIZE;
    HSM_PHYSICAL_SIM_TUBE_DIAGONAL_SIZE = _e874;
    float _e876 = _group_0_binding_0_fs.HSM_USE_IMAGE_FOR_PLACEMENT;
    HSM_USE_IMAGE_FOR_PLACEMENT = _e876;
    float _e878 = _group_0_binding_0_fs.HSM_PLACEMENT_IMAGE_USE_HORIZONTAL;
    HSM_PLACEMENT_IMAGE_USE_HORIZONTAL = _e878;
    float _e880 = _group_0_binding_0_fs.HSM_PLACEMENT_IMAGE_MODE;
    HSM_PLACEMENT_IMAGE_MODE = _e880;
    float _e882 = _group_0_binding_0_fs.HSM_NON_INTEGER_SCALE_OFFSET;
    HSM_NON_INTEGER_SCALE_OFFSET = (_e882 / 100.0);
    float _e885 = _group_0_binding_0_fs.HSM_USE_SNAP_TO_CLOSEST_INT_SCALE;
    HSM_USE_SNAP_TO_CLOSEST_INT_SCALE = _e885;
    float _e886 = HSM_USE_SNAP_TO_CLOSEST_INT_SCALE;
    if ((_e886 > 0.5)) {
        float _e889 = _group_0_binding_0_fs.HSM_SNAP_TO_CLOSEST_INT_SCALE_TOLERANCE;
        local_8 = (_e889 / 100.0);
    } else {
        local_8 = 0.0;
    }
    float _e891 = local_8;
    HSM_SNAP_TO_CLOSEST_INT_SCALE_TOLERANCE = _e891;
    float _e893 = _group_0_binding_0_fs.HSM_SCREEN_POSITION_X;
    HSM_SCREEN_POSITION_X = (_e893 / 1000.0);
    float _e896 = _group_0_binding_0_fs.HSM_SCREEN_POSITION_Y;
    HSM_SCREEN_POSITION_Y = ((-1.0 * _e896) / 1000.0);
    float _e900 = _group_0_binding_0_fs.HSM_CROP_MODE;
    HSM_CROP_MODE = _e900;
    float _e902 = _group_0_binding_0_fs.HSM_CROP_PERCENT_ZOOM;
    HSM_CROP_PERCENT_ZOOM = (_e902 / 100.0);
    float _e905 = _group_0_binding_0_fs.HSM_CROP_PERCENT_TOP;
    HSM_CROP_PERCENT_TOP = (_e905 / 100.0);
    float _e908 = _group_0_binding_0_fs.HSM_CROP_PERCENT_BOTTOM;
    HSM_CROP_PERCENT_BOTTOM = (_e908 / 100.0);
    float _e911 = _group_0_binding_0_fs.HSM_CROP_PERCENT_LEFT;
    HSM_CROP_PERCENT_LEFT = (_e911 / 100.0);
    float _e914 = _group_0_binding_0_fs.HSM_CROP_PERCENT_RIGHT;
    HSM_CROP_PERCENT_RIGHT = (_e914 / 100.0);
    float _e917 = _group_0_binding_0_fs.HSM_CROP_BLACK_THRESHOLD;
    HSM_CROP_BLACK_THRESHOLD = (_e917 / 100.0);
    float _e920 = _group_0_binding_0_fs.HSM_CORE_RES_SAMPLING_MULT_SCANLINE_DIR;
    HSM_CORE_RES_SAMPLING_MULT_SCANLINE_DIR = (_e920 / 100.0);
    float _e923 = _group_0_binding_0_fs.HSM_DOWNSAMPLE_BLUR_SCANLINE_DIR;
    HSM_DOWNSAMPLE_BLUR_SCANLINE_DIR = (_e923 / 100.0);
    float _e926 = _group_0_binding_0_fs.HSM_CORE_RES_SAMPLING_MULT_OPPOSITE_DIR;
    HSM_CORE_RES_SAMPLING_MULT_OPPOSITE_DIR = (_e926 / 100.0);
    float _e929 = _group_0_binding_0_fs.HSM_DOWNSAMPLE_BLUR_OPPOSITE_DIR;
    HSM_DOWNSAMPLE_BLUR_OPPOSITE_DIR = (_e929 / 100.0);
    float _e932 = _group_0_binding_0_fs.HSM_SCANLINE_DIRECTION;
    HSM_SCANLINE_DIRECTION = _e932;
    HSM_USE_GEOM = 0.0;
    float _e934 = _group_0_binding_0_fs.HSM_CURVATURE_MODE;
    HSM_CURVATURE_MODE = _e934;
    float _e936 = _group_0_binding_0_fs.HSM_CURVATURE_3D_RADIUS;
    HSM_CURVATURE_3D_RADIUS = (_e936 / 100.0);
    float _e939 = _group_0_binding_0_fs.HSM_CURVATURE_3D_VIEW_DIST;
    HSM_CURVATURE_3D_VIEW_DIST = (_e939 / 100.0);
    float _e942 = _group_0_binding_0_fs.HSM_CURVATURE_3D_TILT_ANGLE_X;
    HSM_CURVATURE_3D_TILT_ANGLE_X = (_e942 / 100.0);
    float _e945 = _group_0_binding_0_fs.HSM_CURVATURE_3D_TILT_ANGLE_Y;
    HSM_CURVATURE_3D_TILT_ANGLE_Y = (_e945 / 100.0);
    float _e948 = _group_0_binding_0_fs.HSM_CRT_CURVATURE_SCALE;
    HSM_CRT_CURVATURE_SCALE = (_e948 / 100.0);
    float _e951 = _group_0_binding_0_fs.HSM_CACHE_GRAPHICS_ON;
    HSM_CACHE_GRAPHICS_ON = _e951;
    float _e953 = _group_0_binding_0_fs.HSM_CACHE_UPDATE_INDICATOR_MODE;
    HSM_CACHE_UPDATE_INDICATOR_MODE = _e953;
    float _e955 = _group_0_binding_0_fs.HSM_AB_COMPARE_SHOW_MODE;
    HSM_AB_COMPARE_SHOW_MODE = _e955;
    float _e957 = _group_0_binding_0_fs.HSM_AB_COMPARE_AREA;
    HSM_AB_COMPARE_AREA = _e957;
    float _e959 = _group_0_binding_0_fs.HSM_AB_COMPARE_SPLIT_POSITION;
    HSM_AB_COMPARE_SPLIT_POSITION = (_e959 / 100.0);
    float _e962 = _group_0_binding_0_fs.HSM_AB_COMPARE_FREEZE_CRT_TUBE;
    HSM_AB_COMPARE_FREEZE_CRT_TUBE = _e962;
    float _e964 = _group_0_binding_0_fs.HSM_AB_COMPARE_FREEZE_GRAPHICS;
    HSM_AB_COMPARE_FREEZE_GRAPHICS = _e964;
    float _e966 = _group_0_binding_0_fs.HSM_SHOW_PASS_INDEX;
    HSM_SHOW_PASS_INDEX = _e966;
    float _e968 = _group_0_binding_0_fs.HSM_SHOW_PASS_APPLY_SCREEN_COORD;
    HSM_SHOW_PASS_APPLY_SCREEN_COORD = _e968;
    float _e970 = _group_0_binding_0_fs.HSM_SHOW_PASS_ALPHA;
    HSM_SHOW_PASS_ALPHA = _e970;
    float _e972 = _group_0_binding_0_fs.HSM_SCREEN_VIGNETTE_DUALSCREEN_VIS_MODE;
    HSM_SCREEN_VIGNETTE_DUALSCREEN_VIS_MODE = _e972;
    float _e974 = _group_0_binding_0_fs.HSM_MONOCHROME_DUALSCREEN_VIS_MODE;
    HSM_MONOCHROME_DUALSCREEN_VIS_MODE = _e974;
    float _e976 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_MODE;
    HSM_TUBE_DIFFUSE_MODE = _e976;
    float _e978 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_AMOUNT;
    HSM_TUBE_DIFFUSE_IMAGE_AMOUNT = (_e978 / 100.0);
    float _e981 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_DUALSCREEN_VIS_MODE;
    HSM_TUBE_DIFFUSE_IMAGE_DUALSCREEN_VIS_MODE = _e981;
    float _e983 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_COLORIZE_ON;
    HSM_TUBE_DIFFUSE_IMAGE_COLORIZE_ON = _e983;
    float _e985 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_HUE;
    HSM_TUBE_DIFFUSE_IMAGE_HUE = (_e985 / 360.0);
    float _e988 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_SATURATION;
    HSM_TUBE_DIFFUSE_IMAGE_SATURATION = (_e988 / 100.0);
    float _e991 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_BRIGHTNESS;
    HSM_TUBE_DIFFUSE_IMAGE_BRIGHTNESS = (_e991 / 100.0);
    float _e994 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_GAMMA;
    HSM_TUBE_DIFFUSE_IMAGE_GAMMA = _e994;
    float _e996 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_AMBIENT_LIGHTING;
    HSM_TUBE_DIFFUSE_IMAGE_AMBIENT_LIGHTING = (_e996 / 100.0);
    float _e999 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_AMBIENT2_LIGHTING;
    HSM_TUBE_DIFFUSE_IMAGE_AMBIENT2_LIGHTING = (_e999 / 100.0);
    float _e1002 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_SCALE;
    HSM_TUBE_DIFFUSE_IMAGE_SCALE = (_e1002 / 100.0);
    float _e1005 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_SCALE_X;
    HSM_TUBE_DIFFUSE_IMAGE_SCALE_X = (_e1005 / 100.0);
    float _e1008 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_ROTATION;
    HSM_TUBE_DIFFUSE_IMAGE_ROTATION = _e1008;
    float _e1010 = _group_0_binding_0_fs.HSM_TUBE_SHADOW_IMAGE_ON;
    HSM_TUBE_SHADOW_IMAGE_ON = _e1010;
    float _e1012 = _group_0_binding_0_fs.HSM_TUBE_SHADOW_IMAGE_OPACITY;
    HSM_TUBE_SHADOW_IMAGE_OPACITY = (_e1012 / 100.0);
    float _e1015 = _group_0_binding_0_fs.HSM_TUBE_SHADOW_IMAGE_POS_X;
    HSM_TUBE_SHADOW_IMAGE_POS_X = (_e1015 / 100.0);
    float _e1018 = _group_0_binding_0_fs.HSM_TUBE_SHADOW_IMAGE_POS_Y;
    HSM_TUBE_SHADOW_IMAGE_POS_Y = (_e1018 / 100.0);
    float _e1021 = _group_0_binding_0_fs.HSM_TUBE_SHADOW_IMAGE_SCALE_X;
    HSM_TUBE_SHADOW_IMAGE_SCALE_X = (_e1021 / 100.0);
    float _e1024 = _group_0_binding_0_fs.HSM_TUBE_SHADOW_IMAGE_SCALE_Y;
    HSM_TUBE_SHADOW_IMAGE_SCALE_Y = (_e1024 / 100.0);
    float _e1027 = _group_0_binding_0_fs.HSM_TUBE_SHADOW_CURVATURE_SCALE;
    HSM_TUBE_SHADOW_CURVATURE_SCALE = (_e1027 / 100.0);
    float _e1030 = _group_0_binding_0_fs.HSM_TUBE_STATIC_REFLECTION_IMAGE_ON;
    HSM_TUBE_STATIC_REFLECTION_IMAGE_ON = _e1030;
    float _e1032 = _group_0_binding_0_fs.HSM_TUBE_STATIC_REFLECTION_IMAGE_DUALSCREEN_VIS_MODE;
    HSM_TUBE_STATIC_REFLECTION_IMAGE_DUALSCREEN_VIS_MODE = _e1032;
    float _e1034 = _group_0_binding_0_fs.HSM_TUBE_STATIC_REFLECTION_IMAGE_OPACITY;
    HSM_TUBE_STATIC_REFLECTION_IMAGE_OPACITY = (_e1034 / 100.0);
    float _e1037 = _group_0_binding_0_fs.HSM_TUBE_STATIC_OPACITY_DIFFUSE_MULTIPLY;
    HSM_TUBE_STATIC_OPACITY_DIFFUSE_MULTIPLY = (_e1037 / 100.0);
    float _e1040 = _group_0_binding_0_fs.HSM_TUBE_STATIC_BLACK_LEVEL;
    HSM_TUBE_STATIC_BLACK_LEVEL = ((_e1040 / 1000.0) + 1.0);
    float _e1044 = _group_0_binding_0_fs.HSM_TUBE_STATIC_AMBIENT_LIGHTING;
    HSM_TUBE_STATIC_AMBIENT_LIGHTING = (_e1044 / 100.0);
    float _e1047 = _group_0_binding_0_fs.HSM_TUBE_STATIC_AMBIENT2_LIGHTING;
    HSM_TUBE_STATIC_AMBIENT2_LIGHTING = (_e1047 / 100.0);
    float _e1050 = _group_0_binding_0_fs.HSM_TUBE_STATIC_SCALE;
    HSM_TUBE_STATIC_SCALE = (_e1050 / 100.0);
    float _e1053 = _group_0_binding_0_fs.HSM_TUBE_STATIC_SCALE_X;
    HSM_TUBE_STATIC_SCALE_X = (_e1053 / 100.0);
    float _e1056 = _group_0_binding_0_fs.HSM_TUBE_STATIC_POS_X;
    HSM_TUBE_STATIC_POS_X = (_e1056 / -1000.0);
    float _e1059 = _group_0_binding_0_fs.HSM_TUBE_STATIC_POS_Y;
    HSM_TUBE_STATIC_POS_Y = (_e1059 / 1000.0);
    float _e1062 = _group_0_binding_0_fs.HSM_TUBE_STATIC_SHADOW_OPACITY;
    HSM_TUBE_STATIC_SHADOW_OPACITY = (_e1062 / 100.0);
    float _e1065 = _group_0_binding_0_fs.HSM_TUBE_STATIC_DITHER_SAMPLES;
    HSM_TUBE_STATIC_DITHER_SAMPLES = _e1065;
    float _e1067 = _group_0_binding_0_fs.HSM_TUBE_STATIC_DITHER_DISTANCE;
    HSM_TUBE_STATIC_DITHER_DISTANCE = _e1067;
    float _e1069 = _group_0_binding_0_fs.HSM_TUBE_STATIC_DITHER_AMOUNT;
    HSM_TUBE_STATIC_DITHER_AMOUNT = _e1069;
    float _e1071 = _group_0_binding_0_fs.HSM_TUBE_OPACITY;
    HSM_TUBE_OPACITY = (_e1071 / 100.0);
    float _e1074 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_ON;
    HSM_TUBE_COLORED_GEL_IMAGE_ON = _e1074;
    float _e1076 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_SCALE;
    HSM_TUBE_COLORED_GEL_IMAGE_SCALE = (_e1076 / 100.0);
    float _e1079 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_FLIP_HORIZONTAL;
    HSM_TUBE_COLORED_GEL_IMAGE_FLIP_HORIZONTAL = -(((_e1079 * 2.0) - 1.0));
    float _e1084 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_FLIP_VERTICAL;
    HSM_TUBE_COLORED_GEL_IMAGE_FLIP_VERTICAL = -(((_e1084 * 2.0) - 1.0));
    float _e1089 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_DUALSCREEN_VIS_MODE;
    HSM_TUBE_COLORED_GEL_IMAGE_DUALSCREEN_VIS_MODE = _e1089;
    float _e1091 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_MULTIPLY_AMOUNT;
    HSM_TUBE_COLORED_GEL_IMAGE_MULTIPLY_AMOUNT = (_e1091 / 100.0);
    float _e1094 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_ADDITIVE_AMOUNT;
    HSM_TUBE_COLORED_GEL_IMAGE_ADDITIVE_AMOUNT = (_e1094 / 100.0);
    float _e1097 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_NORMAL_AMOUNT;
    HSM_TUBE_COLORED_GEL_IMAGE_NORMAL_AMOUNT = (_e1097 / 100.0);
    float _e1100 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_TRANSPARENCY_THRESHOLD;
    HSM_TUBE_COLORED_GEL_IMAGE_TRANSPARENCY_THRESHOLD = (_e1100 / 100.0);
    float _e1103 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_NORMAL_BRIGHTNESS;
    HSM_TUBE_COLORED_GEL_IMAGE_NORMAL_BRIGHTNESS = (_e1103 / 100.0);
    float _e1106 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_NORMAL_VIGNETTE;
    HSM_TUBE_COLORED_GEL_IMAGE_NORMAL_VIGNETTE = (_e1106 / 100.0);
    float _e1109 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_FAKE_SCANLINE_AMOUNT;
    HSM_TUBE_COLORED_GEL_IMAGE_FAKE_SCANLINE_AMOUNT = (_e1109 / 100.0);
    float _e1112 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_AMBIENT_LIGHTING;
    HSM_TUBE_COLORED_GEL_IMAGE_AMBIENT_LIGHTING = (_e1112 / 100.0);
    float _e1115 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_AMBIENT2_LIGHTING;
    HSM_TUBE_COLORED_GEL_IMAGE_AMBIENT2_LIGHTING = (_e1115 / 100.0);
    HSM_SHOW_CRT_ON_TOP_OF_COLORED_GEL = 0.0;
    float _e1118 = _group_0_binding_0_fs.HSM_DUALSCREEN_MODE;
    HSM_DUALSCREEN_MODE = _e1118;
    float _e1120 = _group_0_binding_0_fs.HSM_DUALSCREEN_CORE_IMAGE_SPLIT_MODE;
    HSM_DUALSCREEN_CORE_IMAGE_SPLIT_MODE = _e1120;
    float _e1122 = _group_0_binding_0_fs.HSM_DUALSCREEN_CORE_IMAGE_SWAP_SCREENS;
    HSM_DUALSCREEN_CORE_IMAGE_SWAP_SCREENS = _e1122;
    float _e1124 = _group_0_binding_0_fs.HSM_DUALSCREEN_CORE_IMAGE_SPLIT_OFFSET;
    HSM_DUALSCREEN_CORE_IMAGE_SPLIT_OFFSET = (_e1124 / 1000.0);
    float _e1127 = _group_0_binding_0_fs.HSM_DUALSCREEN_VIEWPORT_SPLIT_LOCATION;
    HSM_DUALSCREEN_VIEWPORT_SPLIT_LOCATION = (_e1127 / 1000.0);
    float _e1130 = _group_0_binding_0_fs.HSM_DUALSCREEN_SHIFT_POSITION_WITH_SCALE;
    HSM_DUALSCREEN_SHIFT_POSITION_WITH_SCALE = _e1130;
    float _e1132 = _group_0_binding_0_fs.HSM_DUALSCREEN_POSITION_OFFSET_BETWEEN_SCREENS;
    HSM_DUALSCREEN_POSITION_OFFSET_BETWEEN_SCREENS = (_e1132 / 1000.0);
    float _e1135 = _group_0_binding_0_fs.HSM_2ND_SCREEN_ASPECT_RATIO_MODE;
    HSM_2ND_SCREEN_ASPECT_RATIO_MODE = _e1135;
    float _e1137 = _group_0_binding_0_fs.HSM_2ND_SCREEN_INDEPENDENT_SCALE;
    HSM_2ND_SCREEN_INDEPENDENT_SCALE = _e1137;
    float _e1139 = _group_0_binding_0_fs.HSM_2ND_SCREEN_SCALE_OFFSET;
    HSM_2ND_SCREEN_SCALE_OFFSET = (_e1139 / 100.0);
    float _e1142 = _group_0_binding_0_fs.HSM_2ND_SCREEN_POS_X;
    HSM_2ND_SCREEN_POS_X = (_e1142 / 1000.0);
    float _e1145 = _group_0_binding_0_fs.HSM_2ND_SCREEN_POS_Y;
    HSM_2ND_SCREEN_POS_Y = (_e1145 / 1000.0);
    float _e1148 = _group_0_binding_0_fs.HSM_2ND_SCREEN_CROP_PERCENT_ZOOM;
    HSM_2ND_SCREEN_CROP_PERCENT_ZOOM = (_e1148 / 100.0);
    float _e1151 = _group_0_binding_0_fs.HSM_2ND_SCREEN_CROP_PERCENT_TOP;
    HSM_2ND_SCREEN_CROP_PERCENT_TOP = (_e1151 / 100.0);
    float _e1154 = _group_0_binding_0_fs.HSM_2ND_SCREEN_CROP_PERCENT_BOTTOM;
    HSM_2ND_SCREEN_CROP_PERCENT_BOTTOM = (_e1154 / 100.0);
    float _e1157 = _group_0_binding_0_fs.HSM_2ND_SCREEN_CROP_PERCENT_LEFT;
    HSM_2ND_SCREEN_CROP_PERCENT_LEFT = (_e1157 / 100.0);
    float _e1160 = _group_0_binding_0_fs.HSM_2ND_SCREEN_CROP_PERCENT_RIGHT;
    HSM_2ND_SCREEN_CROP_PERCENT_RIGHT = (_e1160 / 100.0);
    float _e1163 = _group_0_binding_0_fs.HSM_SCREEN_REFLECTION_SCALE;
    HSM_SCREEN_REFLECTION_SCALE = (_e1163 / 100.0);
    float _e1166 = _group_0_binding_0_fs.HSM_SCREEN_REFLECTION_POS_X;
    HSM_SCREEN_REFLECTION_POS_X = (_e1166 / 600.0);
    float _e1169 = _group_0_binding_0_fs.HSM_SCREEN_REFLECTION_POS_Y;
    HSM_SCREEN_REFLECTION_POS_Y = (_e1169 / 600.0);
    float _e1172 = _group_0_binding_0_fs.HSM_AMBIENT1_HUE;
    HSM_AMBIENT1_HUE = (_e1172 / 360.0);
    float _e1175 = _group_0_binding_0_fs.HSM_AMBIENT1_SATURATION;
    HSM_AMBIENT1_SATURATION = (_e1175 / 100.0);
    float _e1178 = _group_0_binding_0_fs.HSM_AMBIENT1_VALUE;
    HSM_AMBIENT1_VALUE = (_e1178 / 100.0);
    float _e1181 = _group_0_binding_0_fs.HSM_AMBIENT1_CONTRAST;
    HSM_AMBIENT1_CONTRAST = (_e1181 / 100.0);
    float _e1184 = _group_0_binding_0_fs.HSM_AMBIENT1_SCALE_KEEP_ASPECT;
    HSM_AMBIENT1_SCALE_KEEP_ASPECT = _e1184;
    float _e1186 = _group_0_binding_0_fs.HSM_AMBIENT1_SCALE_INHERIT_MODE;
    HSM_AMBIENT1_SCALE_INHERIT_MODE = _e1186;
    float _e1188 = _group_0_binding_0_fs.HSM_AMBIENT1_SCALE;
    HSM_AMBIENT1_SCALE = (_e1188 / 100.0);
    float _e1191 = _group_0_binding_0_fs.HSM_AMBIENT1_SCALE_X;
    HSM_AMBIENT1_SCALE_X = (_e1191 / 100.0);
    float _e1194 = _group_0_binding_0_fs.HSM_AMBIENT1_ROTATE;
    HSM_AMBIENT1_ROTATE = _e1194;
    float _e1196 = _group_0_binding_0_fs.HSM_AMBIENT1_MIRROR_HORZ;
    HSM_AMBIENT1_MIRROR_HORZ = _e1196;
    float _e1198 = _group_0_binding_0_fs.HSM_AMBIENT1_POS_INHERIT_MODE;
    HSM_AMBIENT1_POS_INHERIT_MODE = _e1198;
    float _e1200 = _group_0_binding_0_fs.HSM_AMBIENT1_POSITION_X;
    HSM_AMBIENT1_POSITION_X = (_e1200 / -1000.0);
    float _e1203 = _group_0_binding_0_fs.HSM_AMBIENT1_POSITION_Y;
    HSM_AMBIENT1_POSITION_Y = ((-1.0 * _e1203) / -1000.0);
    HSM_AMBIENT1_DITHERING_SAMPLES = 0.0;
    float _e1207 = _group_0_binding_0_fs.HSM_AMBIENT2_HUE;
    HSM_AMBIENT2_HUE = (_e1207 / 360.0);
    float _e1210 = _group_0_binding_0_fs.HSM_AMBIENT2_SATURATION;
    HSM_AMBIENT2_SATURATION = (_e1210 / 100.0);
    float _e1213 = _group_0_binding_0_fs.HSM_AMBIENT2_VALUE;
    HSM_AMBIENT2_VALUE = (_e1213 / 100.0);
    float _e1216 = _group_0_binding_0_fs.HSM_AMBIENT2_CONTRAST;
    HSM_AMBIENT2_CONTRAST = (_e1216 / 100.0);
    float _e1219 = _group_0_binding_0_fs.HSM_AMBIENT2_SCALE_KEEP_ASPECT;
    HSM_AMBIENT2_SCALE_KEEP_ASPECT = _e1219;
    float _e1221 = _group_0_binding_0_fs.HSM_AMBIENT2_SCALE_INHERIT_MODE;
    HSM_AMBIENT2_SCALE_INHERIT_MODE = _e1221;
    float _e1223 = _group_0_binding_0_fs.HSM_AMBIENT2_SCALE;
    HSM_AMBIENT2_SCALE = (_e1223 / 100.0);
    float _e1226 = _group_0_binding_0_fs.HSM_AMBIENT2_SCALE_X;
    HSM_AMBIENT2_SCALE_X = (_e1226 / 100.0);
    float _e1229 = _group_0_binding_0_fs.HSM_AMBIENT2_ROTATE;
    HSM_AMBIENT2_ROTATE = _e1229;
    float _e1231 = _group_0_binding_0_fs.HSM_AMBIENT2_MIRROR_HORZ;
    HSM_AMBIENT2_MIRROR_HORZ = _e1231;
    float _e1233 = _group_0_binding_0_fs.HSM_AMBIENT2_POS_INHERIT_MODE;
    HSM_AMBIENT2_POS_INHERIT_MODE = _e1233;
    float _e1235 = _group_0_binding_0_fs.HSM_AMBIENT2_POSITION_X;
    HSM_AMBIENT2_POSITION_X = (_e1235 / -1000.0);
    float _e1238 = _group_0_binding_0_fs.HSM_AMBIENT2_POSITION_Y;
    HSM_AMBIENT2_POSITION_Y = ((-1.0 * _e1238) / -1000.0);
    float _e1242 = _group_0_binding_0_fs.HSM_BZL_OPACITY;
    HSM_BZL_OPACITY = (_e1242 / 100.0);
    float _e1245 = _group_0_binding_0_fs.HSM_BZL_BLEND_MODE;
    HSM_BZL_BLEND_MODE = _e1245;
    float _e1247 = _group_0_binding_0_fs.HSM_BZL_WIDTH;
    HSM_BZL_WIDTH = (_e1247 * 0.0008624);
    float _e1250 = _group_0_binding_0_fs.HSM_BZL_HEIGHT;
    HSM_BZL_HEIGHT = (_e1250 * 0.0008732);
    float _e1253 = _group_0_binding_0_fs.HSM_BZL_INNER_CORNER_RADIUS_SCALE;
    HSM_BZL_INNER_CORNER_RADIUS_SCALE = (_e1253 / 100.0);
    float _e1256 = _group_0_binding_0_fs.HSM_CRT_SCREEN_BLEND_MODE;
    HSM_CRT_SCREEN_BLEND_MODE = _e1256;
    float _e1258 = _group_0_binding_0_fs.HSM_POTATO_SHOW_BG_OVER_SCREEN;
    HSM_POTATO_SHOW_BG_OVER_SCREEN = _e1258;
    float _e1260 = _group_0_binding_0_fs.HSM_BG_BLEND_MODE;
    HSM_BG_BLEND_MODE = _e1260;
    float _e1262 = _group_0_binding_0_fs.HSM_POTATO_COLORIZE_CRT_WITH_BG;
    HSM_POTATO_COLORIZE_CRT_WITH_BG = (_e1262 / 100.0);
    float _e1265 = _group_0_binding_0_fs.HSM_POTATO_COLORIZE_BRIGHTNESS;
    HSM_POTATO_COLORIZE_BRIGHTNESS = (_e1265 / 100.0);
    float _e1268 = _group_0_binding_0_fs.HSM_BG_OPACITY;
    HSM_BG_OPACITY = (_e1268 / 100.0);
    float _e1271 = _group_0_binding_0_fs.HSM_BG_BRIGHTNESS;
    HSM_BG_BRIGHTNESS = (_e1271 / 100.0);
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
    vec2 _e1273 = vTexCoord_2;
    param_136 = _e1273;
    vec2 _e1274 = HSM_GetViewportCoordWithZoomAndPan_u0028_vf2_u003b(param_136);
    viewportCoordTransformed = _e1274;
    vec2 _e1275 = vTexCoord_2;
    param_137 = _e1275;
    vec4 _e1276 = HSM_UpdateGlobalScreenValuesFromCache_u0028_s21_u003b_vf2_u003b(_group_0_binding_6_fs, param_137);
    vec2 _e1277 = SCREEN_COORD;
    cache_bounds_coord = _e1277;
    vec2 _e1278 = cache_bounds_coord;
    param_138 = _e1278;
    bool _e1279 = HHLP_IsOutsideCoordSpace_u0028_vf2_u003b(param_138);
    if (_e1279) {
        FragColor = vec4(0.0, 0.0, 0.0, 0.0);
        return;
    }
    float _e1280 = USE_VERTICAL_SCANLINES;
    TATE = _e1280;
    vec4 _e1285 = _group_0_binding_0_fs.DerezedPassSize;
    prescalex = (vec2(ivec2(uvec2(textureSize(_group_0_binding_2_fs, 0).xy))) / _e1285.xy);
    vec2 _e1288 = CROPPED_ROTATED_SIZE;
    vec2 _e1289 = CROPPED_ROTATED_SIZE;
    vec2 _e1291 = (vec2(1.0) / _e1289);
    float _e1298 = prescalex[0u];
    float _e1300 = prescalex[0u];
    float _e1304 = prescalex[1u];
    float _e1306 = prescalex[1u];
    float _e1309 = TATE;
    SourceSize = (vec4(_e1288.x, _e1288.y, _e1291.x, _e1291.y) * mix(vec4(_e1298, 1.0, (1.0 / _e1300), 1.0), vec4(1.0, _e1304, 1.0, (1.0 / _e1306)), vec4(_e1309)));
    float _e1313 = HSM_GetNoScanlineMode_u0028_();
    no_scanlines = _e1313;
    param_139 = vec2(0.25, 0.25);
    vec4 _e1314 = HSM_GetCroppedTexSample_u0028_s21_u003b_vf2_u003b(_group_0_binding_2_fs, param_139);
    gamma_in = (1.0 / _e1314.w);
    param_140 = vec2(0.75, 0.25);
    vec4 _e1317 = HSM_GetCroppedTexSample_u0028_s21_u003b_vf2_u003b(_group_0_binding_2_fs, param_140);
    intera = _e1317.w;
    float _e1320 = _group_0_binding_0_fs.hiscan;
    hscan = (_e1320 > 0.5);
    float _e1322 = intera;
    float _e1324 = no_scanlines;
    bool _e1327 = hscan;
    interb = (((_e1322 < 0.35) || (_e1324 > 0.025)) && !(_e1327));
    float _e1330 = intera;
    float _e1334 = no_scanlines;
    vgascan = ((abs((_e1330 - 0.5)) < 0.05) && (_e1334 == 0.0));
    float _e1338 = SourceSize[1u];
    float _e1340 = SourceSize[0u];
    float _e1341 = TATE;
    SourceY = mix(_e1338, _e1340, _e1341);
    float _e1343 = HSM_CORE_RES_SAMPLING_MULT_OPPOSITE_DIR;
    hsm_intres = (1.0 / _e1343);
    float _e1345 = hsm_intres;
    sy = _e1345;
    bool _e1346 = vgascan;
    if (_e1346) {
        sy = 0.5;
    } else {
        float _e1347 = intera;
        if ((abs((_e1347 - 0.75)) < 0.05)) {
            sy = 1.0;
        }
    }
    float _e1351 = TATE;
    if ((_e1351 < 0.5)) {
        float _e1353 = sy;
        float _e1355 = sy;
        vec4 _e1357 = SourceSize;
        SourceSize = (_e1357 * vec4(1.0, (1.0 / _e1353), 1.0, _e1355));
    } else {
        float _e1359 = sy;
        float _e1361 = sy;
        vec4 _e1363 = SourceSize;
        SourceSize = (_e1363 * vec4((1.0 / _e1359), 1.0, _e1361, 1.0));
    }
    vec4 _e1365 = texture(_group_0_binding_3_fs, vec2(vec2(0.5, 0.5)));
    raster_bloom_avg_lum_1 = _e1365.w;
    screen_curved_coord_1 = vec2(0.5, 0.5);
    screen_curved_coord_with_overscan_1 = vec2(0.5, 0.5);
    screen_coord_with_overscan_1 = vec2(0.5, 0.5);
    screen_scale_with_overscan_1 = vec2(0.5, 0.5);
    vec2 _e1367 = SCREEN_COORD;
    param_141 = _e1367;
    vec2 _e1368 = SCREEN_SCALE;
    param_142 = _e1368;
    float _e1369 = raster_bloom_avg_lum_1;
    param_143 = _e1369;
    vec2 _e1370 = screen_curved_coord_1;
    param_144 = _e1370;
    vec2 _e1371 = screen_curved_coord_with_overscan_1;
    param_145 = _e1371;
    vec2 _e1372 = screen_coord_with_overscan_1;
    param_146 = _e1372;
    vec2 _e1373 = screen_scale_with_overscan_1;
    param_147 = _e1373;
    vec2 _e1374 = HSM_GetCrtShaderFinalCoordExtraVariables_u0028_vf2_u003b_vf2_u003b_f1_u003b_vf2_u003b_vf2_u003b_vf2_u003b_vf2_u003b(param_141, param_142, param_143, param_144, param_145, param_146, param_147);
    vec2 _e1375 = param_144;
    screen_curved_coord_1 = _e1375;
    vec2 _e1376 = param_145;
    screen_curved_coord_with_overscan_1 = _e1376;
    vec2 _e1377 = param_146;
    screen_coord_with_overscan_1 = _e1377;
    vec2 _e1378 = param_147;
    screen_scale_with_overscan_1 = _e1378;
    screen_curved_coord_with_overscan_and_mirror_1 = _e1374;
    vec2 _e1379 = screen_curved_coord_with_overscan_and_mirror_1;
    pos = _e1379;
    float _e1381 = _group_0_binding_0_fs.smart_ei;
    float _e1383 = TATE;
    smarte = ((_e1381 > 0.01) && (_e1383 < 0.5));
    coffset = vec2(0.5, 0.5);
    vec4 _e1386 = SourceSize;
    ps = _e1386.zw;
    vec2 _e1388 = pos;
    vec4 _e1389 = SourceSize;
    vec2 _e1392 = coffset;
    OGL2Pos = ((_e1388 * _e1389.xy) - _e1392);
    vec2 _e1394 = OGL2Pos;
    fp = fract(_e1394);
    float _e1397 = ps[0u];
    dx = vec2(_e1397, 0.0);
    float _e1400 = ps[1u];
    dy = vec2(0.0, _e1400);
    vec2 _e1402 = dx;
    x2_ = (_e1402 * 2.0);
    vec2 _e1404 = dy;
    y2_ = (_e1404 * 2.0);
    vec2 _e1406 = dx;
    offx = _e1406;
    vec2 _e1407 = x2_;
    off2_ = _e1407;
    vec2 _e1408 = dy;
    offy = _e1408;
    float _e1410 = fp[0u];
    fpx = _e1410;
    float _e1411 = TATE;
    if ((_e1411 > 0.5)) {
        vec2 _e1413 = dy;
        offx = _e1413;
        vec2 _e1414 = y2_;
        off2_ = _e1414;
        vec2 _e1415 = dx;
        offy = _e1415;
        float _e1417 = fp[1u];
        fpx = _e1417;
    }
    float _e1418 = TATE;
    if ((_e1418 < 0.5)) {
        float _e1421 = fp[1u];
        local_9 = _e1421;
    } else {
        float _e1423 = fp[0u];
        local_9 = _e1423;
    }
    float _e1424 = local_9;
    f = _e1424;
    vec2 _e1425 = OGL2Pos;
    vec2 _e1427 = ps;
    vec2 _e1429 = ps;
    pC4_ = ((floor(_e1425) * _e1427) + (_e1429 * 0.5));
    float _e1432 = hsm_intres;
    float _e1434 = TATE;
    bool _e1436 = ((_e1432 == 0.5) && (_e1434 < 0.5));
    phi_3235_ = _e1436;
    if (_e1436) {
        float _e1438 = prescalex[1u];
        phi_3235_ = (_e1438 < 1.5);
    }
    bool _e1441 = phi_3235_;
    bool _e1442 = vgascan;
    if ((_e1441 || _e1442)) {
        float _e1445 = pC4_[1u];
        float _e1448 = _group_0_binding_0_fs.DerezedPassSize[1u];
        float _e1453 = _group_0_binding_0_fs.DerezedPassSize[3u];
        float _e1457 = _group_0_binding_0_fs.DerezedPassSize[3u];
        pC4_[1u] = ((floor((_e1445 * _e1448)) * _e1453) + (0.5 * _e1457));
    }
    float _e1461 = hsm_intres;
    float _e1463 = TATE;
    bool _e1465 = ((_e1461 == 0.5) && (_e1463 > 0.5));
    phi_3264_ = _e1465;
    if (_e1465) {
        float _e1467 = prescalex[0u];
        phi_3264_ = (_e1467 < 1.5);
    }
    bool _e1470 = phi_3264_;
    phi_3272_ = _e1470;
    if (!(_e1470)) {
        bool _e1472 = vgascan;
        float _e1473 = TATE;
        phi_3272_ = (_e1472 && (_e1473 > 0.5));
    }
    bool _e1477 = phi_3272_;
    if (_e1477) {
        float _e1479 = pC4_[0u];
        float _e1482 = _group_0_binding_0_fs.DerezedPassSize[0u];
        float _e1487 = _group_0_binding_0_fs.DerezedPassSize[2u];
        float _e1491 = _group_0_binding_0_fs.DerezedPassSize[2u];
        pC4_[0u] = ((floor((_e1479 * _e1482)) * _e1487) + (0.5 * _e1491));
    }
    bool _e1495 = interb;
    float _e1496 = no_scanlines;
    bool _e1499 = hscan;
    if (((_e1495 && (_e1496 < 0.025)) && !(_e1499))) {
        float _e1503 = pos[1u];
        pC4_[1u] = _e1503;
    } else {
        bool _e1505 = interb;
        if (_e1505) {
            float _e1507 = pC4_[1u];
            float _e1508 = no_scanlines;
            float _e1511 = no_scanlines;
            float _e1514 = f;
            float _e1517 = SourceSize[3u];
            float _e1519 = SourceSize[2u];
            float _e1520 = TATE;
            pC4_[1u] = (_e1507 + (smoothstep((0.4 - (0.5 * _e1508)), (0.6 + (0.5 * _e1511)), _e1514) * mix(_e1517, _e1519, _e1520)));
        }
    }
    bool _e1525 = hscan;
    if (_e1525) {
        float _e1527 = pC4_[0u];
        float _e1529 = pos[1u];
        float _e1532 = pos[0u];
        float _e1534 = pC4_[1u];
        float _e1536 = TATE;
        pC4_ = mix(vec2(_e1527, _e1529), vec2(_e1532, _e1534), vec2(_e1536));
    }
    float _e1540 = _group_0_binding_0_fs.h_sharp;
    zero = exp2(-(_e1540));
    float _e1544 = _group_0_binding_0_fs.s_sharp;
    float _e1545 = zero;
    sharp1_ = (_e1544 * _e1545);
    float _e1548 = SourceSize[0u];
    float _e1550 = SourceSize[1u];
    float _e1551 = TATE;
    idiv = clamp((mix(_e1548, _e1550, _e1551) / 400.0), 1.0, 2.0);
    float _e1556 = prescalex[0u];
    float _e1558 = prescalex[1u];
    float _e1559 = TATE;
    float _e1562 = idiv;
    bool _e1563 = interb;
    fdivider = max(min(mix(_e1556, _e1558, _e1559), 2.0), (_e1562 * (_e1563 ? 1.0 : 0.0)));
    float _e1567 = fpx;
    float _e1569 = fdivider;
    wl3_ = ((2.0 + _e1567) / _e1569);
    float _e1571 = fpx;
    float _e1573 = fdivider;
    wl2_ = ((1.0 + _e1571) / _e1573);
    float _e1575 = fpx;
    float _e1576 = fdivider;
    wl1_ = (_e1575 / _e1576);
    float _e1578 = fpx;
    float _e1580 = fdivider;
    wr1_ = ((1.0 - _e1578) / _e1580);
    float _e1582 = fpx;
    float _e1584 = fdivider;
    wr2_ = ((2.0 - _e1582) / _e1584);
    float _e1586 = fpx;
    float _e1588 = fdivider;
    wr3_ = ((3.0 - _e1586) / _e1588);
    float _e1590 = wl3_;
    float _e1591 = wl3_;
    wl3_ = (_e1591 * _e1590);
    float _e1594 = _group_0_binding_0_fs.h_sharp;
    float _e1596 = wl3_;
    wl3_ = exp2((-(_e1594) * _e1596));
    float _e1599 = wl2_;
    float _e1600 = wl2_;
    wl2_ = (_e1600 * _e1599);
    float _e1603 = _group_0_binding_0_fs.h_sharp;
    float _e1605 = wl2_;
    wl2_ = exp2((-(_e1603) * _e1605));
    float _e1608 = wl1_;
    float _e1609 = wl1_;
    wl1_ = (_e1609 * _e1608);
    float _e1612 = _group_0_binding_0_fs.h_sharp;
    float _e1614 = wl1_;
    wl1_ = exp2((-(_e1612) * _e1614));
    float _e1617 = wr1_;
    float _e1618 = wr1_;
    wr1_ = (_e1618 * _e1617);
    float _e1621 = _group_0_binding_0_fs.h_sharp;
    float _e1623 = wr1_;
    wr1_ = exp2((-(_e1621) * _e1623));
    float _e1626 = wr2_;
    float _e1627 = wr2_;
    wr2_ = (_e1627 * _e1626);
    float _e1630 = _group_0_binding_0_fs.h_sharp;
    float _e1632 = wr2_;
    wr2_ = exp2((-(_e1630) * _e1632));
    float _e1635 = wr3_;
    float _e1636 = wr3_;
    wr3_ = (_e1636 * _e1635);
    float _e1639 = _group_0_binding_0_fs.h_sharp;
    float _e1641 = wr3_;
    wr3_ = exp2((-(_e1639) * _e1641));
    float _e1644 = fpx;
    fp1_ = (1.0 - _e1644);
    float _e1646 = wl3_;
    float _e1647 = sharp1_;
    twl3_ = max((_e1646 - _e1647), 0.0);
    float _e1650 = wl2_;
    float _e1651 = sharp1_;
    float _e1653 = fp1_;
    float _e1654 = fp1_;
    twl2_ = max((_e1650 - _e1651), mix(-0.12, 0.0, (1.0 - (_e1653 * _e1654))));
    float _e1659 = wl1_;
    float _e1660 = sharp1_;
    twl1_ = max((_e1659 - _e1660), -0.12);
    float _e1663 = wr1_;
    float _e1664 = sharp1_;
    twr1_ = max((_e1663 - _e1664), -0.12);
    float _e1667 = wr2_;
    float _e1668 = sharp1_;
    float _e1670 = fpx;
    float _e1671 = fpx;
    twr2_ = max((_e1667 - _e1668), mix(-0.12, 0.0, (1.0 - (_e1670 * _e1671))));
    float _e1676 = wr3_;
    float _e1677 = sharp1_;
    twr3_ = max((_e1676 - _e1677), 0.0);
    float _e1680 = sharp1_;
    sharp = (_e1680 > 0.0);
    bool _e1682 = smarte;
    if (_e1682) {
        twl3_ = 0.0;
        twr3_ = 0.0;
        vec2 _e1683 = pC4_;
        param_148 = _e1683;
        vec4 _e1684 = HSM_GetCroppedTexSample_u0028_s21_u003b_vf2_u003b(_group_0_binding_3_fs, param_148);
        c1_ = _e1684.xyz;
        vec2 _e1686 = pC4_;
        vec2 _e1687 = offy;
        param_149 = (_e1686 + _e1687);
        vec4 _e1689 = HSM_GetCroppedTexSample_u0028_s21_u003b_vf2_u003b(_group_0_binding_3_fs, param_149);
        c2_ = _e1689.xyz;
        vec3 _e1691 = c1_;
        float _e1693 = _group_0_binding_0_fs.sth;
        c1_ = max((_e1691 - vec3(_e1693)), vec3(0.0));
        vec3 _e1698 = c2_;
        float _e1700 = _group_0_binding_0_fs.sth;
        c2_ = max((_e1698 - vec3(_e1700)), vec3(0.0));
    }
    vec2 _e1705 = pC4_;
    vec2 _e1706 = off2_;
    param_150 = (_e1705 - _e1706);
    vec4 _e1708 = HSM_GetCroppedTexSample_u0028_s21_u003b_vf2_u003b(_group_0_binding_2_fs, param_150);
    l3_ = _e1708.xyz;
    vec2 _e1710 = pC4_;
    vec2 _e1711 = offx;
    param_151 = (_e1710 - _e1711);
    vec4 _e1713 = HSM_GetCroppedTexSample_u0028_s21_u003b_vf2_u003b(_group_0_binding_2_fs, param_151);
    l2_ = _e1713.xyz;
    vec2 _e1715 = pC4_;
    param_152 = _e1715;
    vec4 _e1716 = HSM_GetCroppedTexSample_u0028_s21_u003b_vf2_u003b(_group_0_binding_2_fs, param_152);
    l1_ = _e1716.xyz;
    vec2 _e1718 = pC4_;
    vec2 _e1719 = offx;
    param_153 = (_e1718 + _e1719);
    vec4 _e1721 = HSM_GetCroppedTexSample_u0028_s21_u003b_vf2_u003b(_group_0_binding_2_fs, param_153);
    r1_ = _e1721.xyz;
    vec2 _e1723 = pC4_;
    vec2 _e1724 = off2_;
    param_154 = (_e1723 + _e1724);
    vec4 _e1726 = HSM_GetCroppedTexSample_u0028_s21_u003b_vf2_u003b(_group_0_binding_2_fs, param_154);
    r2_ = _e1726.xyz;
    vec2 _e1728 = pC4_;
    vec2 _e1729 = offx;
    vec2 _e1731 = off2_;
    param_155 = ((_e1728 + _e1729) + _e1731);
    vec4 _e1733 = HSM_GetCroppedTexSample_u0028_s21_u003b_vf2_u003b(_group_0_binding_2_fs, param_155);
    r3_ = _e1733.xyz;
    vec3 _e1735 = l1_;
    vec3 _e1736 = r1_;
    vec3 _e1738 = l2_;
    vec3 _e1739 = r2_;
    colmin = min(min(_e1735, _e1736), min(_e1738, _e1739));
    vec3 _e1742 = l1_;
    vec3 _e1743 = r1_;
    vec3 _e1745 = l2_;
    vec3 _e1746 = r2_;
    colmax = max(max(_e1742, _e1743), max(_e1745, _e1746));
    bool _e1749 = smarte;
    if (_e1749) {
        float _e1751 = _group_0_binding_0_fs.smart_ei;
        float _e1753 = c1_[1u];
        float _e1756 = _group_0_binding_0_fs.ei_limit;
        pc = min((_e1751 * _e1753), _e1756);
        float _e1759 = _group_0_binding_0_fs.smart_ei;
        float _e1761 = c1_[1u];
        float _e1763 = c1_[0u];
        float _e1767 = _group_0_binding_0_fs.ei_limit;
        pl = min((_e1759 * max(_e1761, _e1763)), _e1767);
        float _e1770 = _group_0_binding_0_fs.smart_ei;
        float _e1772 = c1_[1u];
        float _e1774 = c1_[2u];
        float _e1778 = _group_0_binding_0_fs.ei_limit;
        pr = min((_e1770 * max(_e1772, _e1774)), _e1778);
        float _e1780 = wl1_;
        float _e1781 = pc;
        float _e1783 = wl1_;
        twl1_ = max((_e1780 - _e1781), (0.01 * _e1783));
        float _e1786 = wr1_;
        float _e1787 = pc;
        float _e1789 = wr1_;
        twr1_ = max((_e1786 - _e1787), (0.01 * _e1789));
        float _e1792 = wl2_;
        float _e1793 = pl;
        float _e1795 = wl2_;
        twl2_ = max((_e1792 - _e1793), (0.01 * _e1795));
        float _e1798 = wr2_;
        float _e1799 = pr;
        float _e1801 = wr2_;
        twr2_ = max((_e1798 - _e1799), (0.01 * _e1801));
    }
    vec3 _e1804 = l3_;
    float _e1805 = twl3_;
    vec3 _e1807 = l2_;
    float _e1808 = twl2_;
    vec3 _e1811 = l1_;
    float _e1812 = twl1_;
    vec3 _e1815 = r1_;
    float _e1816 = twr1_;
    vec3 _e1819 = r2_;
    float _e1820 = twr2_;
    vec3 _e1823 = r3_;
    float _e1824 = twr3_;
    float _e1827 = twl3_;
    float _e1828 = twl2_;
    float _e1830 = twl1_;
    float _e1832 = twr1_;
    float _e1834 = twr2_;
    float _e1836 = twr3_;
    color1_ = (((((((_e1804 * _e1805) + (_e1807 * _e1808)) + (_e1811 * _e1812)) + (_e1815 * _e1816)) + (_e1819 * _e1820)) + (_e1823 * _e1824)) / vec3((((((_e1827 + _e1828) + _e1830) + _e1832) + _e1834) + _e1836)));
    bool _e1840 = sharp;
    if (_e1840) {
        vec3 _e1841 = color1_;
        vec3 _e1842 = colmin;
        vec3 _e1843 = colmax;
        vec3 _e1845 = color1_;
        float _e1847 = _group_0_binding_0_fs.ring;
        color1_ = clamp(mix(clamp(_e1841, _e1842, _e1843), _e1845, vec3(_e1847)), vec3(0.0), vec3(1.0));
    }
    ts = 0.025;
    luma = vec3(0.2126, 0.7152, 0.0722);
    float _e1854 = l2_[0u];
    float _e1856 = l2_[1u];
    float _e1859 = l2_[2u];
    lm2_ = max(max(_e1854, _e1856), _e1859);
    float _e1862 = l1_[0u];
    float _e1864 = l1_[1u];
    float _e1867 = l1_[2u];
    lm1_ = max(max(_e1862, _e1864), _e1867);
    float _e1870 = r1_[0u];
    float _e1872 = r1_[1u];
    float _e1875 = r1_[2u];
    rm1_ = max(max(_e1870, _e1872), _e1875);
    float _e1878 = r2_[0u];
    float _e1880 = r2_[1u];
    float _e1883 = r2_[2u];
    rm2_ = max(max(_e1878, _e1880), _e1883);
    float _e1885 = twl2_;
    vec3 _e1887 = l2_;
    vec3 _e1888 = luma;
    float _e1890 = ts;
    swl2_ = (max(_e1885, 0.0) * (dot(_e1887, _e1888) + _e1890));
    float _e1893 = twl1_;
    vec3 _e1895 = l1_;
    vec3 _e1896 = luma;
    float _e1898 = ts;
    swl1_ = (max(_e1893, 0.0) * (dot(_e1895, _e1896) + _e1898));
    float _e1901 = twr1_;
    vec3 _e1903 = r1_;
    vec3 _e1904 = luma;
    float _e1906 = ts;
    swr1_ = (max(_e1901, 0.0) * (dot(_e1903, _e1904) + _e1906));
    float _e1909 = twr2_;
    vec3 _e1911 = r2_;
    vec3 _e1912 = luma;
    float _e1914 = ts;
    swr2_ = (max(_e1909, 0.0) * (dot(_e1911, _e1912) + _e1914));
    float _e1917 = lm2_;
    float _e1918 = swl2_;
    float _e1920 = lm1_;
    float _e1921 = swl1_;
    float _e1924 = rm1_;
    float _e1925 = swr1_;
    float _e1928 = rm2_;
    float _e1929 = swr2_;
    float _e1932 = swl2_;
    float _e1933 = swl1_;
    float _e1935 = swr1_;
    float _e1937 = swr2_;
    fscolor1_ = (((((_e1917 * _e1918) + (_e1920 * _e1921)) + (_e1924 * _e1925)) + (_e1928 * _e1929)) / (((_e1932 + _e1933) + _e1935) + _e1937));
    float _e1941 = color1_[0u];
    float _e1943 = color1_[1u];
    float _e1946 = color1_[2u];
    float _e1948 = fscolor1_;
    float _e1950 = _group_0_binding_0_fs.spike;
    scolor1_ = vec3(clamp(mix(max(max(_e1941, _e1943), _e1946), _e1948, _e1950), 0.0, 1.0));
    bool _e1954 = interb;
    if (!(_e1954)) {
        vec3 _e1956 = color1_;
        float _e1958 = _group_0_binding_0_fs.scangamma;
        float _e1959 = gamma_in;
        color1_ = pow(_e1956, vec3((_e1958 / _e1959)));
    }
    bool _e1963 = interb;
    bool _e1965 = hscan;
    if ((!(_e1963) && !(_e1965))) {
        vec2 _e1968 = offy;
        vec2 _e1969 = pC4_;
        pC4_ = (_e1969 + _e1968);
        float _e1971 = hsm_intres;
        float _e1973 = TATE;
        bool _e1975 = ((_e1971 == 0.5) && (_e1973 < 0.5));
        phi_3858_ = _e1975;
        if (_e1975) {
            float _e1977 = prescalex[1u];
            phi_3858_ = (_e1977 < 1.5);
        }
        bool _e1980 = phi_3858_;
        bool _e1981 = vgascan;
        if ((_e1980 || _e1981)) {
            float _e1984 = pos[1u];
            float _e1986 = offy[1u];
            float _e1991 = _group_0_binding_0_fs.DerezedPassSize[1u];
            float _e1996 = _group_0_binding_0_fs.DerezedPassSize[3u];
            float _e2000 = _group_0_binding_0_fs.DerezedPassSize[3u];
            pC4_[1u] = ((floor(((_e1984 + (0.33 * _e1986)) * _e1991)) * _e1996) + (0.5 * _e2000));
        }
        float _e2004 = hsm_intres;
        float _e2006 = TATE;
        bool _e2008 = ((_e2004 == 0.5) && (_e2006 > 0.5));
        phi_3892_ = _e2008;
        if (_e2008) {
            float _e2010 = prescalex[0u];
            phi_3892_ = (_e2010 < 1.5);
        }
        bool _e2013 = phi_3892_;
        phi_3900_ = _e2013;
        if (!(_e2013)) {
            bool _e2015 = vgascan;
            float _e2016 = TATE;
            phi_3900_ = (_e2015 && (_e2016 > 0.5));
        }
        bool _e2020 = phi_3900_;
        if (_e2020) {
            float _e2022 = pos[0u];
            float _e2024 = offy[0u];
            float _e2029 = _group_0_binding_0_fs.DerezedPassSize[0u];
            float _e2034 = _group_0_binding_0_fs.DerezedPassSize[2u];
            float _e2038 = _group_0_binding_0_fs.DerezedPassSize[2u];
            pC4_[0u] = ((floor(((_e2022 + (0.33 * _e2024)) * _e2029)) * _e2034) + (0.5 * _e2038));
        }
        vec2 _e2042 = pC4_;
        vec2 _e2043 = off2_;
        param_156 = (_e2042 - _e2043);
        vec4 _e2045 = HSM_GetCroppedTexSample_u0028_s21_u003b_vf2_u003b(_group_0_binding_2_fs, param_156);
        l3_ = _e2045.xyz;
        vec2 _e2047 = pC4_;
        vec2 _e2048 = offx;
        param_157 = (_e2047 - _e2048);
        vec4 _e2050 = HSM_GetCroppedTexSample_u0028_s21_u003b_vf2_u003b(_group_0_binding_2_fs, param_157);
        l2_ = _e2050.xyz;
        vec2 _e2052 = pC4_;
        param_158 = _e2052;
        vec4 _e2053 = HSM_GetCroppedTexSample_u0028_s21_u003b_vf2_u003b(_group_0_binding_2_fs, param_158);
        l1_ = _e2053.xyz;
        vec2 _e2055 = pC4_;
        vec2 _e2056 = offx;
        param_159 = (_e2055 + _e2056);
        vec4 _e2058 = HSM_GetCroppedTexSample_u0028_s21_u003b_vf2_u003b(_group_0_binding_2_fs, param_159);
        r1_ = _e2058.xyz;
        vec2 _e2060 = pC4_;
        vec2 _e2061 = off2_;
        param_160 = (_e2060 + _e2061);
        vec4 _e2063 = HSM_GetCroppedTexSample_u0028_s21_u003b_vf2_u003b(_group_0_binding_2_fs, param_160);
        r2_ = _e2063.xyz;
        vec2 _e2065 = pC4_;
        vec2 _e2066 = offx;
        vec2 _e2068 = off2_;
        param_161 = ((_e2065 + _e2066) + _e2068);
        vec4 _e2070 = HSM_GetCroppedTexSample_u0028_s21_u003b_vf2_u003b(_group_0_binding_2_fs, param_161);
        r3_ = _e2070.xyz;
        vec3 _e2072 = l1_;
        vec3 _e2073 = r1_;
        vec3 _e2075 = l2_;
        vec3 _e2076 = r2_;
        colmin = min(min(_e2072, _e2073), min(_e2075, _e2076));
        vec3 _e2079 = l1_;
        vec3 _e2080 = r1_;
        vec3 _e2082 = l2_;
        vec3 _e2083 = r2_;
        colmax = max(max(_e2079, _e2080), max(_e2082, _e2083));
        bool _e2086 = smarte;
        if (_e2086) {
            float _e2088 = _group_0_binding_0_fs.smart_ei;
            float _e2090 = c2_[1u];
            float _e2093 = _group_0_binding_0_fs.ei_limit;
            pc_1 = min((_e2088 * _e2090), _e2093);
            float _e2096 = _group_0_binding_0_fs.smart_ei;
            float _e2098 = c2_[1u];
            float _e2100 = c2_[0u];
            float _e2104 = _group_0_binding_0_fs.ei_limit;
            pl_1 = min((_e2096 * max(_e2098, _e2100)), _e2104);
            float _e2107 = _group_0_binding_0_fs.smart_ei;
            float _e2109 = c2_[1u];
            float _e2111 = c2_[2u];
            float _e2115 = _group_0_binding_0_fs.ei_limit;
            pr_1 = min((_e2107 * max(_e2109, _e2111)), _e2115);
            float _e2117 = wl1_;
            float _e2118 = pc_1;
            float _e2120 = wl1_;
            twl1_ = max((_e2117 - _e2118), (0.01 * _e2120));
            float _e2123 = wr1_;
            float _e2124 = pc_1;
            float _e2126 = wr1_;
            twr1_ = max((_e2123 - _e2124), (0.01 * _e2126));
            float _e2129 = wl2_;
            float _e2130 = pl_1;
            float _e2132 = wl2_;
            twl2_ = max((_e2129 - _e2130), (0.01 * _e2132));
            float _e2135 = wr2_;
            float _e2136 = pr_1;
            float _e2138 = wr2_;
            twr2_ = max((_e2135 - _e2136), (0.01 * _e2138));
        }
        vec3 _e2141 = l3_;
        float _e2142 = twl3_;
        vec3 _e2144 = l2_;
        float _e2145 = twl2_;
        vec3 _e2148 = l1_;
        float _e2149 = twl1_;
        vec3 _e2152 = r1_;
        float _e2153 = twr1_;
        vec3 _e2156 = r2_;
        float _e2157 = twr2_;
        vec3 _e2160 = r3_;
        float _e2161 = twr3_;
        float _e2164 = twl3_;
        float _e2165 = twl2_;
        float _e2167 = twl1_;
        float _e2169 = twr1_;
        float _e2171 = twr2_;
        float _e2173 = twr3_;
        color2_ = (((((((_e2141 * _e2142) + (_e2144 * _e2145)) + (_e2148 * _e2149)) + (_e2152 * _e2153)) + (_e2156 * _e2157)) + (_e2160 * _e2161)) / vec3((((((_e2164 + _e2165) + _e2167) + _e2169) + _e2171) + _e2173)));
        bool _e2177 = sharp;
        if (_e2177) {
            vec3 _e2178 = color2_;
            vec3 _e2179 = colmin;
            vec3 _e2180 = colmax;
            vec3 _e2182 = color2_;
            float _e2184 = _group_0_binding_0_fs.ring;
            color2_ = clamp(mix(clamp(_e2178, _e2179, _e2180), _e2182, vec3(_e2184)), vec3(0.0), vec3(1.0));
        }
        float _e2191 = l2_[0u];
        float _e2193 = l2_[1u];
        float _e2196 = l2_[2u];
        lm2_ = max(max(_e2191, _e2193), _e2196);
        float _e2199 = l1_[0u];
        float _e2201 = l1_[1u];
        float _e2204 = l1_[2u];
        lm1_ = max(max(_e2199, _e2201), _e2204);
        float _e2207 = r1_[0u];
        float _e2209 = r1_[1u];
        float _e2212 = r1_[2u];
        rm1_ = max(max(_e2207, _e2209), _e2212);
        float _e2215 = r2_[0u];
        float _e2217 = r2_[1u];
        float _e2220 = r2_[2u];
        rm2_ = max(max(_e2215, _e2217), _e2220);
        float _e2222 = twl2_;
        vec3 _e2224 = l2_;
        vec3 _e2225 = luma;
        float _e2227 = ts;
        swl2_ = (max(_e2222, 0.0) * (dot(_e2224, _e2225) + _e2227));
        float _e2230 = twl1_;
        vec3 _e2232 = l1_;
        vec3 _e2233 = luma;
        float _e2235 = ts;
        swl1_ = (max(_e2230, 0.0) * (dot(_e2232, _e2233) + _e2235));
        float _e2238 = twr1_;
        vec3 _e2240 = r1_;
        vec3 _e2241 = luma;
        float _e2243 = ts;
        swr1_ = (max(_e2238, 0.0) * (dot(_e2240, _e2241) + _e2243));
        float _e2246 = twr2_;
        vec3 _e2248 = r2_;
        vec3 _e2249 = luma;
        float _e2251 = ts;
        swr2_ = (max(_e2246, 0.0) * (dot(_e2248, _e2249) + _e2251));
        float _e2254 = lm2_;
        float _e2255 = swl2_;
        float _e2257 = lm1_;
        float _e2258 = swl1_;
        float _e2261 = rm1_;
        float _e2262 = swr1_;
        float _e2265 = rm2_;
        float _e2266 = swr2_;
        float _e2269 = swl2_;
        float _e2270 = swl1_;
        float _e2272 = swr1_;
        float _e2274 = swr2_;
        fscolor2_ = (((((_e2254 * _e2255) + (_e2257 * _e2258)) + (_e2261 * _e2262)) + (_e2265 * _e2266)) / (((_e2269 + _e2270) + _e2272) + _e2274));
        float _e2278 = color2_[0u];
        float _e2280 = color2_[1u];
        float _e2283 = color2_[2u];
        float _e2285 = fscolor2_;
        float _e2287 = _group_0_binding_0_fs.spike;
        scolor2_ = vec3(clamp(mix(max(max(_e2278, _e2280), _e2283), _e2285, _e2287), 0.0, 1.0));
        vec3 _e2291 = color2_;
        float _e2293 = _group_0_binding_0_fs.scangamma;
        float _e2294 = gamma_in;
        color2_ = pow(_e2291, vec3((_e2293 / _e2294)));
    }
    vec3 _e2298 = color1_;
    ctmp = _e2298;
    w3_ = 1.0;
    vec3 _e2299 = color1_;
    color_3 = _e2299;
    one = vec3(1.0, 1.0, 1.0);
    bool _e2300 = hscan;
    if (_e2300) {
        vec3 _e2301 = color1_;
        color2_ = _e2301;
        vec3 _e2302 = scolor1_;
        scolor2_ = _e2302;
    }
    bool _e2303 = interb;
    if (!(_e2303)) {
        float _e2306 = _group_0_binding_0_fs.ssharp;
        float _e2308 = scolor1_[0u];
        float _e2310 = scolor2_[0u];
        vec3 _e2313 = color1_;
        vec3 _e2314 = luma;
        vec3 _e2316 = color2_;
        vec3 _e2317 = luma;
        ssub = (_e2306 * max(abs((_e2308 - _e2310)), abs((dot(_e2313, _e2314) - dot(_e2316, _e2317)))));
        float _e2324 = _group_0_binding_0_fs.scanline1_;
        float _e2326 = _group_0_binding_0_fs.scanline2_;
        float _e2327 = ssub;
        float _e2329 = scolor1_[0u];
        float _e2333 = f;
        shape1_ = mix(_e2324, (_e2326 + ((_e2327 * _e2329) * 35.0)), _e2333);
        float _e2336 = _group_0_binding_0_fs.scanline1_;
        float _e2338 = _group_0_binding_0_fs.scanline2_;
        float _e2339 = ssub;
        float _e2341 = scolor2_[0u];
        float _e2345 = f;
        shape2_ = mix(_e2336, (_e2338 + ((_e2339 * _e2341) * 35.0)), (1.0 - _e2345));
        float _e2348 = f;
        param_162 = _e2348;
        float _e2349 = st_u0028_f1_u003b(param_162);
        wt1_ = _e2349;
        float _e2350 = f;
        param_163 = (1.0 - _e2350);
        float _e2352 = st_u0028_f1_u003b(param_163);
        wt2_ = _e2352;
        vec3 _e2353 = color1_;
        float _e2354 = wt1_;
        vec3 _e2356 = color2_;
        float _e2357 = wt2_;
        color00_ = ((_e2353 * _e2354) + (_e2356 * _e2357));
        vec3 _e2360 = scolor1_;
        float _e2361 = wt1_;
        vec3 _e2363 = scolor2_;
        float _e2364 = wt2_;
        scolor0_ = ((_e2360 * _e2361) + (_e2363 * _e2364));
        vec3 _e2367 = color00_;
        float _e2368 = wt1_;
        float _e2369 = wt2_;
        ctmp = (_e2367 / vec3((_e2368 + _e2369)));
        vec3 _e2373 = scolor0_;
        float _e2374 = wt1_;
        float _e2375 = wt2_;
        sctmp = (_e2373 / vec3((_e2374 + _e2375)));
        vec3 _e2379 = sctmp;
        vec3 _e2380 = scolor1_;
        float _e2382 = _group_0_binding_0_fs.beam_size;
        cref1_ = mix(_e2379, _e2380, vec3(_e2382));
        float _e2386 = cref1_[0u];
        float _e2388 = cref1_[1u];
        float _e2391 = cref1_[2u];
        float _e2394 = _group_0_binding_0_fs.scan_falloff;
        creff1_ = pow(max(max(_e2386, _e2388), _e2391), _e2394);
        vec3 _e2396 = sctmp;
        vec3 _e2397 = scolor2_;
        float _e2399 = _group_0_binding_0_fs.beam_size;
        cref2_ = mix(_e2396, _e2397, vec3(_e2399));
        float _e2403 = cref2_[0u];
        float _e2405 = cref2_[1u];
        float _e2408 = cref2_[2u];
        float _e2411 = _group_0_binding_0_fs.scan_falloff;
        creff2_ = pow(max(max(_e2403, _e2405), _e2408), _e2411);
        float _e2414 = _group_0_binding_0_fs.tds;
        if ((_e2414 > 0.5)) {
            float _e2417 = _group_0_binding_0_fs.scanline2_;
            float _e2418 = shape1_;
            float _e2419 = creff1_;
            shape1_ = mix(_e2417, _e2418, _e2419);
            float _e2422 = _group_0_binding_0_fs.scanline2_;
            float _e2423 = shape2_;
            float _e2424 = creff2_;
            shape2_ = mix(_e2422, _e2423, _e2424);
        }
        float _e2426 = f;
        f1_ = _e2426;
        float _e2427 = f;
        f2_ = (1.0 - _e2427);
        float _e2430 = color1_[0u];
        float _e2432 = color1_[1u];
        float _e2435 = color1_[2u];
        mc1_ = (max(max(_e2430, _e2432), _e2435) + 1e-10);
        float _e2439 = color2_[0u];
        float _e2441 = color2_[1u];
        float _e2444 = color2_[2u];
        mc2_ = (max(max(_e2439, _e2441), _e2444) + 1e-10);
        vec3 _e2447 = color1_;
        float _e2448 = mc1_;
        cref1_ = (_e2447 / vec3(_e2448));
        vec3 _e2451 = color2_;
        float _e2452 = mc2_;
        cref2_ = (_e2451 / vec3(_e2452));
        float _e2456 = _group_0_binding_0_fs.gsl;
        if ((_e2456 < 0.5)) {
            float _e2458 = f1_;
            param_164 = _e2458;
            float _e2459 = creff1_;
            param_165 = _e2459;
            float _e2460 = shape1_;
            param_166 = _e2460;
            vec3 _e2461 = cref1_;
            param_167 = _e2461;
            vec3 _e2462 = sw0_u0028_f1_u003b_f1_u003b_f1_u003b_vf3_u003b(param_164, param_165, param_166, param_167);
            w1_ = _e2462;
            float _e2463 = f2_;
            param_168 = _e2463;
            float _e2464 = creff2_;
            param_169 = _e2464;
            float _e2465 = shape2_;
            param_170 = _e2465;
            vec3 _e2466 = cref2_;
            param_171 = _e2466;
            vec3 _e2467 = sw0_u0028_f1_u003b_f1_u003b_f1_u003b_vf3_u003b(param_168, param_169, param_170, param_171);
            w2_ = _e2467;
        } else {
            float _e2469 = _group_0_binding_0_fs.gsl;
            if ((_e2469 == 1.0)) {
                float _e2471 = f1_;
                param_172 = _e2471;
                float _e2472 = creff1_;
                param_173 = _e2472;
                float _e2473 = shape1_;
                param_174 = _e2473;
                vec3 _e2474 = cref1_;
                param_175 = _e2474;
                vec3 _e2475 = sw1_u0028_f1_u003b_f1_u003b_f1_u003b_vf3_u003b(param_172, param_173, param_174, param_175);
                w1_ = _e2475;
                float _e2476 = f2_;
                param_176 = _e2476;
                float _e2477 = creff2_;
                param_177 = _e2477;
                float _e2478 = shape2_;
                param_178 = _e2478;
                vec3 _e2479 = cref2_;
                param_179 = _e2479;
                vec3 _e2480 = sw1_u0028_f1_u003b_f1_u003b_f1_u003b_vf3_u003b(param_176, param_177, param_178, param_179);
                w2_ = _e2480;
            } else {
                float _e2481 = f1_;
                param_180 = _e2481;
                float _e2482 = creff1_;
                param_181 = _e2482;
                float _e2483 = shape1_;
                param_182 = _e2483;
                vec3 _e2484 = cref1_;
                param_183 = _e2484;
                vec3 _e2485 = sw2_u0028_f1_u003b_f1_u003b_f1_u003b_vf3_u003b(param_180, param_181, param_182, param_183);
                w1_ = _e2485;
                float _e2486 = f2_;
                param_184 = _e2486;
                float _e2487 = creff2_;
                param_185 = _e2487;
                float _e2488 = shape2_;
                param_186 = _e2488;
                vec3 _e2489 = cref2_;
                param_187 = _e2489;
                vec3 _e2490 = sw2_u0028_f1_u003b_f1_u003b_f1_u003b_vf3_u003b(param_184, param_185, param_186, param_187);
                w2_ = _e2490;
            }
        }
        vec3 _e2491 = w1_;
        vec3 _e2492 = w2_;
        w3_1 = (_e2491 + _e2492);
        float _e2495 = w3_1[0u];
        float _e2497 = w3_1[1u];
        float _e2500 = w3_1[2u];
        wf1_ = max(max(_e2495, _e2497), _e2500);
        float _e2502 = wf1_;
        if ((_e2502 > 1.0)) {
            float _e2504 = wf1_;
            wf1_ = (1.0 / _e2504);
            float _e2506 = wf1_;
            vec3 _e2507 = w1_;
            w1_ = (_e2507 * _e2506);
            float _e2509 = wf1_;
            vec3 _e2510 = w2_;
            w2_ = (_e2510 * _e2509);
        }
        float _e2513 = _group_0_binding_0_fs.clips;
        if ((abs(_e2513) > 0.005)) {
            float _e2516 = mc1_;
            sy = _e2516;
            float _e2518 = _group_0_binding_0_fs.clips;
            vec3 _e2520 = w1_;
            one = mix(vec3(1.0, 1.0, 1.0), _e2520, bvec3((_e2518 > 0.0)));
            float _e2524 = cref1_[0u];
            float _e2526 = cref1_[1u];
            float _e2529 = cref1_[2u];
            sat_3 = (1.0001 - min(min(_e2524, _e2526), _e2529));
            vec3 _e2532 = color1_;
            vec3 _e2533 = color1_;
            float _e2534 = sat_3;
            param_188 = pow(_e2533, (vec3(0.7, 0.7, 0.7) - vec3((0.325 * _e2534))));
            float _e2539 = sy;
            param_189 = _e2539;
            vec3 _e2540 = plant_u0028_vf3_u003b_f1_u003b(param_188, param_189);
            float _e2541 = sat_3;
            vec3 _e2543 = one;
            float _e2546 = _group_0_binding_0_fs.clips;
            color1_ = mix(_e2532, _e2540, ((_e2543 * pow(_e2541, 0.3333)) * abs(_e2546)));
            float _e2550 = mc2_;
            sy = _e2550;
            float _e2552 = _group_0_binding_0_fs.clips;
            vec3 _e2554 = w2_;
            one = mix(vec3(1.0, 1.0, 1.0), _e2554, bvec3((_e2552 > 0.0)));
            float _e2558 = cref2_[0u];
            float _e2560 = cref2_[1u];
            float _e2563 = cref2_[2u];
            sat_3 = (1.0001 - min(min(_e2558, _e2560), _e2563));
            vec3 _e2566 = color2_;
            vec3 _e2567 = color2_;
            float _e2568 = sat_3;
            param_190 = pow(_e2567, (vec3(0.7, 0.7, 0.7) - vec3((0.325 * _e2568))));
            float _e2573 = sy;
            param_191 = _e2573;
            vec3 _e2574 = plant_u0028_vf3_u003b_f1_u003b(param_190, param_191);
            float _e2575 = sat_3;
            vec3 _e2577 = one;
            float _e2580 = _group_0_binding_0_fs.clips;
            color2_ = mix(_e2566, _e2574, ((_e2577 * pow(_e2575, 0.3333)) * abs(_e2580)));
        }
        vec3 _e2584 = color1_;
        param_192 = _e2584;
        vec3 _e2585 = gc_u0028_vf3_u003b(param_192);
        vec3 _e2586 = w1_;
        vec3 _e2588 = color2_;
        param_193 = _e2588;
        vec3 _e2589 = gc_u0028_vf3_u003b(param_193);
        vec3 _e2590 = w2_;
        color_3 = ((_e2585 * _e2586) + (_e2589 * _e2590));
        vec3 _e2593 = color_3;
        color_3 = min(_e2593, vec3(1.0));
    }
    bool _e2596 = interb;
    if (_e2596) {
        vec3 _e2597 = color1_;
        param_194 = _e2597;
        vec3 _e2598 = gc_u0028_vf3_u003b(param_194);
        color_3 = _e2598;
    }
    float _e2600 = ctmp[0u];
    float _e2602 = ctmp[1u];
    float _e2605 = ctmp[2u];
    colmx = max(max(_e2600, _e2602), _e2605);
    bool _e2607 = interb;
    if (!(_e2607)) {
        vec3 _e2609 = color_3;
        float _e2610 = gamma_in;
        float _e2612 = _group_0_binding_0_fs.scangamma;
        color_3 = pow(_e2609, vec3((_e2610 / _e2612)));
    }
    vec3 _e2616 = color_3;
    float _e2617 = colmx;
    FragColor = vec4(_e2616.x, _e2616.y, _e2616.z, _e2617);
    bool _e2622 = HSM_GetUseFakeScanlines_u0028_();
    if (_e2622) {
        vec2 _e2623 = TUBE_DIFFUSE_COORD;
        param_195 = _e2623;
        param_196 = 1.0;
        vec2 _e2624 = TUBE_DIFFUSE_SCALE;
        param_197 = _e2624;
        vec2 _e2625 = TUBE_SCALE;
        param_198 = _e2625;
        float _e2626 = TUBE_DIFFUSE_ASPECT;
        param_199 = _e2626;
        param_200 = 1.0;
        vec2 _e2627 = HSM_GetTubeCurvedCoord_u0028_vf2_u003b_f1_u003b_vf2_u003b_vf2_u003b_f1_u003b_f1_u003b(param_195, param_196, param_197, param_198, param_199, param_200);
        tube_curved_coord_1 = _e2627;
        float _e2629 = _group_0_binding_0_fs.HSM_FAKE_SCANLINE_OPACITY;
        vec4 _e2631 = FragColor;
        param_201 = _e2631;
        vec2 _e2632 = screen_scale_with_overscan_1;
        param_202 = _e2632;
        vec2 _e2633 = screen_coord_with_overscan_1;
        param_203 = _e2633;
        vec2 _e2634 = screen_curved_coord_with_overscan_1;
        param_204 = _e2634;
        vec2 _e2635 = tube_curved_coord_1;
        param_205 = _e2635;
        param_206 = (_e2629 / 100.0);
        vec4 _e2636 = HSM_ApplyScanlineMask_u0028_vf4_u003b_vf2_u003b_vf2_u003b_vf2_u003b_vf2_u003b_f1_u003b(param_201, param_202, param_203, param_204, param_205, param_206);
        FragColor = _e2636;
    }
    return;
}

void main() {
    vec2 vTexCoord = _vs2fs_location0;
    vTexCoord_2 = vTexCoord;
    main_1();
    vec4 _e3 = FragColor;
    _fs2p_location0 = _e3;
    return;
}

// Baked by tools/potato-bake (lot POTATO-GL): do not edit.
