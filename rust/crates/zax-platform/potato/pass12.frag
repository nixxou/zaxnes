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

uniform highp sampler2D _group_0_binding_7_fs;

uniform highp sampler2D _group_0_binding_5_fs;

vec2 vTexCoord_2 = vec2(0.0);

uniform highp sampler2D _group_0_binding_8_fs;

vec4 FragColor = vec4(0.0);

uniform highp sampler2D _group_0_binding_2_fs;

uniform highp sampler2D _group_0_binding_3_fs;

uniform highp sampler2D _group_0_binding_4_fs;

smooth in vec2 _vs2fs_location0;
layout(location = 0) out vec4 _fs2p_location0;

vec4 HSM_ApplyGamma_u0028_vf4_u003b_f1_u003b(inout vec4 in_color, inout float in_gamma) {
    vec3 out_color = vec3(0.0);
    vec4 _e643 = in_color;
    float _e645 = in_gamma;
    out_color = pow(_e643.xyz, vec3((1.0 / _e645)));
    vec3 _e649 = out_color;
    float _e651 = in_color[3u];
    return vec4(_e649.x, _e649.y, _e649.z, _e651);
}

vec4 HSM_Linearize_u0028_vf4_u003b_f1_u003b(inout vec4 in_color_1, inout float encoded_gamma) {
    vec4 param = vec4(0.0);
    float param_1 = 0.0;
    float _e644 = encoded_gamma;
    vec4 _e646 = in_color_1;
    param = _e646;
    param_1 = (1.0 / _e644);
    vec4 _e647 = HSM_ApplyGamma_u0028_vf4_u003b_f1_u003b(param, param_1);
    return _e647;
}

float humbar_u0028_f1_u003b(inout float pos) {
    float local = 0.0;
    float local_1 = 0.0;
    float _e644 = _group_0_binding_0_fs.barintensity;
    if ((_e644 == 0.0)) {
        return 1.0;
    } else {
        float _e647 = _group_0_binding_0_fs.barintensity;
        if ((_e647 >= 0.0)) {
            float _e649 = pos;
            local = _e649;
        } else {
            float _e650 = pos;
            local = (1.0 - _e650);
        }
        float _e652 = local;
        pos = _e652;
        float _e653 = pos;
        uint _e655 = _group_0_binding_0_fs.FrameCount;
        float _e656 = float(_e655);
        float _e658 = _group_0_binding_0_fs.barspeed;
        float _e664 = _group_0_binding_0_fs.barspeed;
        pos = fract((_e653 + ((_e656 - (floor((_e656 / _e658)) * _e658)) / (_e664 - 1.0))));
        float _e670 = _group_0_binding_0_fs.barintensity;
        if ((_e670 < 0.0)) {
            float _e672 = pos;
            local_1 = _e672;
        } else {
            float _e673 = pos;
            local_1 = (1.0 - _e673);
        }
        float _e675 = local_1;
        pos = _e675;
        float _e677 = _group_0_binding_0_fs.barintensity;
        float _e680 = _group_0_binding_0_fs.barintensity;
        float _e681 = pos;
        return ((1.0 - _e677) + (_e680 * _e681));
    }
}

vec3 noise_u0028_vf3_u003b(inout vec3 v) {
    float _e642 = _group_0_binding_0_fs.addnoised;
    if ((_e642 < 0.0)) {
        float _e645 = _group_0_binding_0_fs.addnoised;
        v[2u] = -(_e645);
    } else {
        float _e649 = v[2u];
        v[2u] = ((_e649 - (floor((_e649 / 6001.0)) * 6001.0)) / 1753.0);
    }
    vec3 _e656 = v;
    vec3 _e658 = v;
    vec3 _e662 = v;
    v = ((fract(_e656) + fract((_e658 * 10000.0))) + fract((_e662 * 0.0001)));
    vec3 _e666 = v;
    v = (_e666 + vec3(0.12345, 0.6789, 0.314159));
    vec3 _e668 = v;
    vec3 _e669 = v;
    vec3 _e670 = v;
    v = fract(((_e668 * dot(_e669, _e670)) * 123.456));
    vec3 _e675 = v;
    vec3 _e676 = v;
    vec3 _e677 = v;
    v = fract(((_e675 * dot(_e676, _e677)) * 123.456));
    vec3 _e682 = v;
    vec3 _e683 = v;
    vec3 _e684 = v;
    v = fract(((_e682 * dot(_e683, _e684)) * 123.456));
    vec3 _e689 = v;
    vec3 _e690 = v;
    vec3 _e691 = v;
    v = fract(((_e689 * dot(_e690, _e691)) * 123.456));
    vec3 _e696 = v;
    return _e696;
}

vec3 declip_u0028_vf3_u003b_f1_u003b(inout vec3 c, inout float b) {
    float m = 0.0;
    float _e644 = c[0u];
    float _e646 = c[1u];
    float _e649 = c[2u];
    m = max(max(_e644, _e646), _e649);
    float _e651 = m;
    float _e652 = b;
    if ((_e651 > _e652)) {
        vec3 _e654 = c;
        float _e655 = b;
        float _e657 = m;
        c = ((_e654 * _e655) / vec3(_e657));
    }
    vec3 _e660 = c;
    return _e660;
}

vec3 plant_u0028_vf3_u003b_f1_u003b(inout vec3 tar, inout float r) {
    float t = 0.0;
    float _e644 = tar[0u];
    float _e646 = tar[1u];
    float _e649 = tar[2u];
    t = (max(max(_e644, _e646), _e649) + 1e-5);
    vec3 _e652 = tar;
    float _e653 = r;
    float _e655 = t;
    return ((_e652 * _e653) / vec3(_e655));
}

float SlotMask_u0028_vf2_u003b_f1_u003b_f1_u003b(inout vec2 pos_1, inout float m_1, inout float swidth) {
    float mlen = 0.0;
    float px = 0.0;
    float py = 0.0;
    float slot_dark = 0.0;
    float slot = 0.0;
    float _e649 = _group_0_binding_0_fs.slotmask;
    float _e651 = _group_0_binding_0_fs.slotmask1_;
    if (((_e649 + _e651) == 0.0)) {
        return 1.0;
    } else {
        float _e655 = pos_1[1u];
        float _e657 = _group_0_binding_0_fs.slotms;
        pos_1[1u] = floor((_e655 / _e657));
        float _e661 = swidth;
        mlen = (_e661 * 2.0);
        float _e664 = pos_1[0u];
        float _e665 = mlen;
        float _e666 = (0.99999 * _e665);
        px = floor((_e664 - (floor((_e664 / _e666)) * _e666)));
        float _e673 = pos_1[1u];
        float _e675 = _group_0_binding_0_fs.double_slot;
        float _e681 = _group_0_binding_0_fs.double_slot;
        py = floor(((fract((_e673 / (2.0 * _e675))) * 2.0) * _e681));
        float _e685 = _group_0_binding_0_fs.slotmask1_;
        float _e688 = _group_0_binding_0_fs.slotmask;
        float _e690 = m_1;
        slot_dark = mix((1.0 - _e685), (1.0 - _e688), _e690);
        slot = 1.0;
        float _e692 = py;
        float _e694 = px;
        float _e695 = swidth;
        if (((_e692 == 0.0) && (_e694 < _e695))) {
            float _e698 = slot_dark;
            slot = _e698;
        } else {
            float _e699 = py;
            float _e701 = _group_0_binding_0_fs.double_slot;
            float _e703 = px;
            float _e704 = swidth;
            if (((_e699 == _e701) && (_e703 >= _e704))) {
                float _e707 = slot_dark;
                slot = _e707;
            }
        }
        float _e708 = slot;
        return _e708;
    }
}

vec3 Mask_u0028_vf2_u003b_f1_u003b_f1_u003b(inout vec2 pos_2, inout float mx, inout float mb) {
    vec3 mask = vec3(0.0);
    vec3 one = vec3(0.0);
    float mc = 0.0;
    float line = 0.0;
    float odd = 0.0;
    float maskmin = 0.0;
    float _e650 = _group_0_binding_0_fs.maskDark;
    float _e652 = _group_0_binding_0_fs.maskDark;
    float _e654 = _group_0_binding_0_fs.maskDark;
    mask = vec3(_e650, _e652, _e654);
    one = vec3(1.0, 1.0, 1.0);
    float _e657 = _group_0_binding_0_fs.shadowMask;
    if ((_e657 == 0.0)) {
        float _e660 = _group_0_binding_0_fs.maskstr;
        mc = (1.0 - max(_e660, 0.0));
        float _e664 = pos_2[0u];
        pos_2[0u] = fract((_e664 * 0.5));
        float _e669 = pos_2[0u];
        if ((_e669 < 0.49)) {
            mask[0u] = 1.0;
            float _e672 = mc;
            mask[1u] = _e672;
            mask[2u] = 1.0;
        } else {
            float _e675 = mc;
            mask[0u] = _e675;
            mask[1u] = 1.0;
            float _e678 = mc;
            mask[2u] = _e678;
        }
    } else {
        float _e681 = _group_0_binding_0_fs.shadowMask;
        if ((_e681 == 1.0)) {
            float _e684 = _group_0_binding_0_fs.maskLight;
            line = _e684;
            odd = 0.0;
            float _e686 = pos_2[0u];
            if ((fract((_e686 / 6.0)) < 0.49)) {
                odd = 1.0;
            }
            float _e691 = pos_2[1u];
            float _e692 = odd;
            if ((fract(((_e691 + _e692) / 2.0)) < 0.49)) {
                float _e698 = _group_0_binding_0_fs.maskDark;
                line = _e698;
            }
            float _e700 = pos_2[0u];
            pos_2[0u] = floor((_e700 - (floor((_e700 / 3.0)) * 3.0)));
            float _e708 = pos_2[0u];
            if ((_e708 < 0.5)) {
                float _e711 = _group_0_binding_0_fs.maskLight;
                mask[0u] = _e711;
            } else {
                float _e714 = pos_2[0u];
                if ((_e714 < 1.5)) {
                    float _e717 = _group_0_binding_0_fs.maskLight;
                    mask[1u] = _e717;
                } else {
                    float _e720 = _group_0_binding_0_fs.maskLight;
                    mask[2u] = _e720;
                }
            }
            float _e722 = line;
            vec3 _e723 = mask;
            mask = (_e723 * _e722);
        } else {
            float _e726 = _group_0_binding_0_fs.shadowMask;
            if ((_e726 == 2.0)) {
                float _e729 = pos_2[0u];
                pos_2[0u] = floor((_e729 - (floor((_e729 / 3.0)) * 3.0)));
                float _e737 = pos_2[0u];
                if ((_e737 < 0.5)) {
                    float _e740 = _group_0_binding_0_fs.maskLight;
                    mask[0u] = _e740;
                } else {
                    float _e743 = pos_2[0u];
                    if ((_e743 < 1.5)) {
                        float _e746 = _group_0_binding_0_fs.maskLight;
                        mask[1u] = _e746;
                    } else {
                        float _e749 = _group_0_binding_0_fs.maskLight;
                        mask[2u] = _e749;
                    }
                }
            } else {
                float _e752 = _group_0_binding_0_fs.shadowMask;
                if ((_e752 == 3.0)) {
                    float _e755 = pos_2[1u];
                    float _e758 = pos_2[0u];
                    pos_2[0u] = (_e758 + (_e755 * 3.0));
                    float _e762 = pos_2[0u];
                    pos_2[0u] = fract((_e762 / 6.0));
                    float _e767 = pos_2[0u];
                    if ((_e767 < 0.3)) {
                        float _e770 = _group_0_binding_0_fs.maskLight;
                        mask[0u] = _e770;
                    } else {
                        float _e773 = pos_2[0u];
                        if ((_e773 < 0.6)) {
                            float _e776 = _group_0_binding_0_fs.maskLight;
                            mask[1u] = _e776;
                        } else {
                            float _e779 = _group_0_binding_0_fs.maskLight;
                            mask[2u] = _e779;
                        }
                    }
                } else {
                    float _e782 = _group_0_binding_0_fs.shadowMask;
                    if ((_e782 == 4.0)) {
                        vec2 _e784 = pos_2;
                        pos_2 = floor((_e784 * vec2(1.0, 0.5)));
                        float _e788 = pos_2[1u];
                        float _e791 = pos_2[0u];
                        pos_2[0u] = (_e791 + (_e788 * 3.0));
                        float _e795 = pos_2[0u];
                        pos_2[0u] = fract((_e795 / 6.0));
                        float _e800 = pos_2[0u];
                        if ((_e800 < 0.3)) {
                            float _e803 = _group_0_binding_0_fs.maskLight;
                            mask[0u] = _e803;
                        } else {
                            float _e806 = pos_2[0u];
                            if ((_e806 < 0.6)) {
                                float _e809 = _group_0_binding_0_fs.maskLight;
                                mask[1u] = _e809;
                            } else {
                                float _e812 = _group_0_binding_0_fs.maskLight;
                                mask[2u] = _e812;
                            }
                        }
                    } else {
                        float _e815 = _group_0_binding_0_fs.shadowMask;
                        if ((_e815 == 5.0)) {
                            mask = vec3(0.0, 0.0, 0.0);
                            float _e818 = pos_2[0u];
                            pos_2[0u] = fract((_e818 / 2.0));
                            float _e823 = pos_2[0u];
                            if ((_e823 < 0.49)) {
                                mask[0u] = 1.0;
                                mask[2u] = 1.0;
                            } else {
                                mask[1u] = 1.0;
                            }
                            vec3 _e828 = one;
                            vec3 _e829 = mask;
                            float _e831 = _group_0_binding_0_fs.mcut;
                            vec3 _e834 = one;
                            vec3 _e835 = mask;
                            float _e837 = _group_0_binding_0_fs.maskstr;
                            float _e840 = mx;
                            mask = clamp(mix(mix(_e828, _e829, vec3(_e831)), mix(_e834, _e835, vec3(_e837)), vec3(_e840)), vec3(0.0), vec3(1.0));
                        } else {
                            float _e847 = _group_0_binding_0_fs.shadowMask;
                            if ((_e847 == 6.0)) {
                                mask = vec3(0.0, 0.0, 0.0);
                                float _e850 = pos_2[0u];
                                pos_2[0u] = floor((_e850 - (floor((_e850 / 3.0)) * 3.0)));
                                float _e858 = pos_2[0u];
                                if ((_e858 < 0.5)) {
                                    mask[0u] = 1.0;
                                } else {
                                    float _e862 = pos_2[0u];
                                    if ((_e862 < 1.5)) {
                                        mask[1u] = 1.0;
                                    } else {
                                        mask[2u] = 1.0;
                                    }
                                }
                                vec3 _e866 = one;
                                vec3 _e867 = mask;
                                float _e869 = _group_0_binding_0_fs.mcut;
                                vec3 _e872 = one;
                                vec3 _e873 = mask;
                                float _e875 = _group_0_binding_0_fs.maskstr;
                                float _e878 = mx;
                                mask = clamp(mix(mix(_e866, _e867, vec3(_e869)), mix(_e872, _e873, vec3(_e875)), vec3(_e878)), vec3(0.0), vec3(1.0));
                            } else {
                                float _e885 = _group_0_binding_0_fs.shadowMask;
                                if ((_e885 == 7.0)) {
                                    mask = vec3(0.0, 0.0, 0.0);
                                    float _e888 = pos_2[0u];
                                    pos_2[0u] = fract((_e888 / 2.0));
                                    float _e893 = pos_2[0u];
                                    if ((_e893 < 0.49)) {
                                        mask = vec3(0.0, 0.0, 0.0);
                                    } else {
                                        mask = vec3(1.0, 1.0, 1.0);
                                    }
                                    vec3 _e895 = one;
                                    vec3 _e896 = mask;
                                    float _e898 = _group_0_binding_0_fs.mcut;
                                    vec3 _e901 = one;
                                    vec3 _e902 = mask;
                                    float _e904 = _group_0_binding_0_fs.maskstr;
                                    float _e907 = mx;
                                    mask = clamp(mix(mix(_e895, _e896, vec3(_e898)), mix(_e901, _e902, vec3(_e904)), vec3(_e907)), vec3(0.0), vec3(1.0));
                                } else {
                                    float _e914 = _group_0_binding_0_fs.shadowMask;
                                    if ((_e914 == 8.0)) {
                                        mask = vec3(0.0, 0.0, 0.0);
                                        float _e917 = pos_2[0u];
                                        pos_2[0u] = fract((_e917 / 3.0));
                                        float _e922 = pos_2[0u];
                                        if ((_e922 < 0.3)) {
                                            mask = vec3(0.0, 0.0, 0.0);
                                        } else {
                                            float _e925 = pos_2[0u];
                                            if ((_e925 < 0.6)) {
                                                mask = vec3(1.0, 1.0, 1.0);
                                            } else {
                                                mask = vec3(1.0, 1.0, 1.0);
                                            }
                                        }
                                        vec3 _e927 = one;
                                        vec3 _e928 = mask;
                                        float _e930 = _group_0_binding_0_fs.mcut;
                                        vec3 _e933 = one;
                                        vec3 _e934 = mask;
                                        float _e936 = _group_0_binding_0_fs.maskstr;
                                        float _e939 = mx;
                                        mask = clamp(mix(mix(_e927, _e928, vec3(_e930)), mix(_e933, _e934, vec3(_e936)), vec3(_e939)), vec3(0.0), vec3(1.0));
                                    } else {
                                        float _e946 = _group_0_binding_0_fs.shadowMask;
                                        if ((_e946 == 9.0)) {
                                            mask = vec3(0.0, 0.0, 0.0);
                                            float _e949 = pos_2[0u];
                                            pos_2[0u] = fract((_e949 / 3.0));
                                            float _e954 = pos_2[0u];
                                            if ((_e954 < 0.3)) {
                                                mask = vec3(0.0, 0.0, 0.0);
                                            } else {
                                                float _e957 = pos_2[0u];
                                                if ((_e957 < 0.6)) {
                                                    mask[0u] = vec2(1.0, 1.0).x;
                                                    mask[2u] = vec2(1.0, 1.0).y;
                                                } else {
                                                    mask[1u] = 1.0;
                                                }
                                            }
                                            vec3 _e964 = one;
                                            vec3 _e965 = mask;
                                            float _e967 = _group_0_binding_0_fs.mcut;
                                            vec3 _e970 = one;
                                            vec3 _e971 = mask;
                                            float _e973 = _group_0_binding_0_fs.maskstr;
                                            float _e976 = mx;
                                            mask = clamp(mix(mix(_e964, _e965, vec3(_e967)), mix(_e970, _e971, vec3(_e973)), vec3(_e976)), vec3(0.0), vec3(1.0));
                                        } else {
                                            float _e983 = _group_0_binding_0_fs.shadowMask;
                                            if ((_e983 == 10.0)) {
                                                mask = vec3(0.0, 0.0, 0.0);
                                                float _e986 = pos_2[0u];
                                                pos_2[0u] = fract((_e986 * 0.25));
                                                float _e991 = pos_2[0u];
                                                if ((_e991 < 0.2)) {
                                                    mask = vec3(0.0, 0.0, 0.0);
                                                } else {
                                                    float _e994 = pos_2[0u];
                                                    if ((_e994 < 0.4)) {
                                                        mask[0u] = 1.0;
                                                    } else {
                                                        float _e998 = pos_2[0u];
                                                        if ((_e998 < 0.7)) {
                                                            mask[1u] = 1.0;
                                                        } else {
                                                            mask[2u] = 1.0;
                                                        }
                                                    }
                                                }
                                                vec3 _e1002 = one;
                                                vec3 _e1003 = mask;
                                                float _e1005 = _group_0_binding_0_fs.mcut;
                                                vec3 _e1008 = one;
                                                vec3 _e1009 = mask;
                                                float _e1011 = _group_0_binding_0_fs.maskstr;
                                                float _e1014 = mx;
                                                mask = clamp(mix(mix(_e1002, _e1003, vec3(_e1005)), mix(_e1008, _e1009, vec3(_e1011)), vec3(_e1014)), vec3(0.0), vec3(1.0));
                                            } else {
                                                float _e1021 = _group_0_binding_0_fs.shadowMask;
                                                if ((_e1021 == 11.0)) {
                                                    mask = vec3(0.0, 0.0, 0.0);
                                                    float _e1024 = pos_2[0u];
                                                    pos_2[0u] = fract((_e1024 * 0.25));
                                                    float _e1029 = pos_2[0u];
                                                    if ((_e1029 < 0.2)) {
                                                        mask[0u] = 1.0;
                                                    } else {
                                                        float _e1033 = pos_2[0u];
                                                        if ((_e1033 < 0.4)) {
                                                            mask[0u] = vec2(1.0, 1.0).x;
                                                            mask[1u] = vec2(1.0, 1.0).y;
                                                        } else {
                                                            float _e1040 = pos_2[0u];
                                                            if ((_e1040 < 0.7)) {
                                                                mask[1u] = vec2(1.0, 1.0).x;
                                                                mask[2u] = vec2(1.0, 1.0).y;
                                                            } else {
                                                                mask[2u] = 1.0;
                                                            }
                                                        }
                                                    }
                                                    vec3 _e1047 = one;
                                                    vec3 _e1048 = mask;
                                                    float _e1050 = _group_0_binding_0_fs.mcut;
                                                    vec3 _e1053 = one;
                                                    vec3 _e1054 = mask;
                                                    float _e1056 = _group_0_binding_0_fs.maskstr;
                                                    float _e1059 = mx;
                                                    mask = clamp(mix(mix(_e1047, _e1048, vec3(_e1050)), mix(_e1053, _e1054, vec3(_e1056)), vec3(_e1059)), vec3(0.0), vec3(1.0));
                                                } else {
                                                    float _e1066 = _group_0_binding_0_fs.shadowMask;
                                                    if ((_e1066 == 12.0)) {
                                                        mask = vec3(0.0, 0.0, 0.0);
                                                        float _e1069 = pos_2[0u];
                                                        pos_2[0u] = floor((_e1069 - (floor((_e1069 / 7.0)) * 7.0)));
                                                        float _e1077 = pos_2[0u];
                                                        if ((_e1077 < 0.5)) {
                                                            mask = vec3(0.0, 0.0, 0.0);
                                                        } else {
                                                            float _e1080 = pos_2[0u];
                                                            if ((_e1080 < 2.5)) {
                                                                mask[0u] = 1.0;
                                                            } else {
                                                                float _e1084 = pos_2[0u];
                                                                if ((_e1084 < 4.5)) {
                                                                    mask[1u] = 1.0;
                                                                } else {
                                                                    mask[2u] = 1.0;
                                                                }
                                                            }
                                                        }
                                                        vec3 _e1088 = one;
                                                        vec3 _e1089 = mask;
                                                        float _e1091 = _group_0_binding_0_fs.mcut;
                                                        vec3 _e1094 = one;
                                                        vec3 _e1095 = mask;
                                                        float _e1097 = _group_0_binding_0_fs.maskstr;
                                                        float _e1100 = mx;
                                                        mask = clamp(mix(mix(_e1088, _e1089, vec3(_e1091)), mix(_e1094, _e1095, vec3(_e1097)), vec3(_e1100)), vec3(0.0), vec3(1.0));
                                                    } else {
                                                        mask = vec3(0.0, 0.0, 0.0);
                                                        float _e1107 = pos_2[0u];
                                                        pos_2[0u] = floor((_e1107 - (floor((_e1107 / 6.0)) * 6.0)));
                                                        float _e1115 = pos_2[0u];
                                                        if ((_e1115 < 0.5)) {
                                                            mask = vec3(0.0, 0.0, 0.0);
                                                        } else {
                                                            float _e1118 = pos_2[0u];
                                                            if ((_e1118 < 1.5)) {
                                                                mask[0u] = 1.0;
                                                            } else {
                                                                float _e1122 = pos_2[0u];
                                                                if ((_e1122 < 2.5)) {
                                                                    mask[0u] = vec2(1.0, 1.0).x;
                                                                    mask[1u] = vec2(1.0, 1.0).y;
                                                                } else {
                                                                    float _e1129 = pos_2[0u];
                                                                    if ((_e1129 < 3.5)) {
                                                                        mask = vec3(1.0, 1.0, 1.0);
                                                                    } else {
                                                                        float _e1132 = pos_2[0u];
                                                                        if ((_e1132 < 4.5)) {
                                                                            mask[1u] = vec2(1.0, 1.0).x;
                                                                            mask[2u] = vec2(1.0, 1.0).y;
                                                                        } else {
                                                                            mask[2u] = 1.0;
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        vec3 _e1139 = one;
                                                        vec3 _e1140 = mask;
                                                        float _e1142 = _group_0_binding_0_fs.mcut;
                                                        vec3 _e1145 = one;
                                                        vec3 _e1146 = mask;
                                                        float _e1148 = _group_0_binding_0_fs.maskstr;
                                                        float _e1151 = mx;
                                                        mask = clamp(mix(mix(_e1139, _e1140, vec3(_e1142)), mix(_e1145, _e1146, vec3(_e1148)), vec3(_e1151)), vec3(0.0), vec3(1.0));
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
    float _e1158 = _group_0_binding_0_fs.mask_layout;
    if ((_e1158 > 0.5)) {
        vec3 _e1160 = mask;
        mask = _e1160.xzy;
    }
    float _e1163 = mask[0u];
    float _e1165 = mask[1u];
    float _e1168 = mask[2u];
    maskmin = min(min(_e1163, _e1165), _e1168);
    vec3 _e1170 = mask;
    float _e1171 = maskmin;
    float _e1175 = _group_0_binding_0_fs.maskboost;
    float _e1177 = mb;
    float _e1181 = maskmin;
    return (((_e1170 - vec3(_e1171)) * (1.0 + ((_e1175 - 1.0) * _e1177))) + vec3(_e1181));
}

float igc_u0028_f1_u003b(inout float mc_1) {
    float _e641 = mc_1;
    float _e643 = _group_0_binding_0_fs.gamma_c;
    return pow(_e641, _e643);
}

vec2 HSM_RotateCoordinate_u0028_vf2_u003b_f1_u003b(inout vec2 in_coord, inout float rotation) {
    float abs_rotation = 0.0;
    vec2 ctr_coord = vec2(0.0);
    float _e644 = rotation;
    if ((_e644 == 0.0)) {
        vec2 _e646 = in_coord;
        return _e646;
    }
    float _e647 = rotation;
    abs_rotation = abs(_e647);
    vec2 _e649 = in_coord;
    ctr_coord = (_e649 - vec2(0.5));
    float _e652 = abs_rotation;
    vec2 _e654 = ctr_coord;
    float _e656 = abs_rotation;
    float _e658 = abs_rotation;
    float _e661 = ctr_coord[1u];
    float _e664 = ctr_coord[0u];
    float _e668 = abs_rotation;
    float _e671 = abs_rotation;
    float _e674 = ctr_coord[1u];
    float _e676 = ctr_coord[0u];
    ctr_coord = (((_e654 * (1.0 - _e652)) + (vec2(-(_e661), _e664) * (clamp(_e656, 0.0, 1.0) * _e658))) + (vec2(_e674, -(_e676)) * (abs(clamp(_e668, -1.0, 0.0)) * _e671)));
    float _e681 = rotation;
    if ((_e681 < 0.0)) {
        vec2 _e683 = ctr_coord;
        ctr_coord = (_e683 * -1.0);
    }
    vec2 _e685 = ctr_coord;
    return (_e685 + vec2(0.5));
}

vec2 HSM_GetRotatedDerezedSize_u0028_() {
    float _e640 = HSM_ROTATE_CORE_IMAGE;
    vec4 _e643 = _group_0_binding_0_fs.DerezedPassSize;
    float _e646 = HSM_ROTATE_CORE_IMAGE;
    vec4 _e650 = _group_0_binding_0_fs.DerezedPassSize;
    return ((_e643.yx * abs(_e640)) + (_e650.xy * (1.0 - abs(_e646))));
}

vec4 HSM_GetTexSampleFromSampleStartAndSize_u0028_s21_u003b_vf2_u003b_vf2_u003b_vf2_u003b(highp sampler2D in_sampler, inout vec2 in_screen_coord, inout vec2 sample_start_pixel_coord, inout vec2 window_size) {
    vec2 core_prepped_size = vec2(0.0);
    vec2 px_coord = vec2(0.0);
    vec2 sample_coord = vec2(0.0);
    vec2 param_3 = vec2(0.0);
    float param_4 = 0.0;
    vec4 out_color_1 = vec4(0.0);
    vec2 _e651 = HSM_GetRotatedDerezedSize_u0028_();
    core_prepped_size = _e651;
    float _e652 = HSM_DUALSCREEN_MODE;
    if ((_e652 > 0.0)) {
        float _e654 = HSM_FLIP_CORE_VERTICAL;
        if ((_e654 == -1.0)) {
            float _e657 = in_screen_coord[1u];
            in_screen_coord[1u] = (1.0 - _e657);
        }
    }
    vec2 _e660 = SAMPLE_AREA_START_PIXEL_COORD;
    vec2 _e661 = in_screen_coord;
    vec2 _e662 = window_size;
    px_coord = (_e660 + (_e661 * _e662));
    vec2 _e665 = px_coord;
    vec2 _e666 = core_prepped_size;
    sample_coord = (_e665 / _e666);
    vec2 _e668 = sample_coord;
    param_3 = _e668;
    float _e669 = HSM_ROTATE_CORE_IMAGE;
    param_4 = _e669;
    vec2 _e670 = HSM_RotateCoordinate_u0028_vf2_u003b_f1_u003b(param_3, param_4);
    sample_coord = _e670;
    vec2 _e671 = sample_coord;
    vec4 _e672 = texture(in_sampler, vec2(_e671));
    out_color_1 = _e672;
    vec4 _e673 = out_color_1;
    return _e673;
}

vec4 HSM_GetCroppedTexSample_u0028_s21_u003b_vf2_u003b(highp sampler2D in_sampler_1, inout vec2 in_screen_coord_1) {
    vec2 param_6 = vec2(0.0);
    vec2 param_7 = vec2(0.0);
    vec2 param_8 = vec2(0.0);
    vec2 _e646 = in_screen_coord_1;
    param_6 = _e646;
    vec2 _e647 = SAMPLE_AREA_START_PIXEL_COORD;
    param_7 = _e647;
    vec2 _e648 = CROPPED_ROTATED_SIZE;
    param_8 = _e648;
    vec4 _e649 = HSM_GetTexSampleFromSampleStartAndSize_u0028_s21_u003b_vf2_u003b_vf2_u003b_vf2_u003b(in_sampler_1, param_6, param_7, param_8);
    return _e649;
}

void fetch_pixel_u0028_vf3_u003b_vf3_u003b_vf3_u003b_vf2_u003b_vf2_u003b(inout vec3 c_1, inout vec3 b_1, inout vec3 g, inout vec2 coord, inout vec2 bcoord) {
    float stepx = 0.0;
    float stepy = 0.0;
    float ds = 0.0;
    vec2 dx = vec2(0.0);
    vec2 dy = vec2(0.0);
    float posx = 0.0;
    float posy = 0.0;
    vec2 rc = vec2(0.0);
    vec2 gc = vec2(0.0);
    vec2 bc = vec2(0.0);
    float r1_ = 0.0;
    float g1_ = 0.0;
    float b1_ = 0.0;
    vec3 d = vec3(0.0);
    vec2 param_9 = vec2(0.0);
    vec2 param_10 = vec2(0.0);
    vec2 param_11 = vec2(0.0);
    vec2 param_12 = vec2(0.0);
    vec2 param_13 = vec2(0.0);
    vec2 param_14 = vec2(0.0);
    stepx = 0.5;
    stepy = 0.5;
    float _e666 = _group_0_binding_0_fs.dcscalemode;
    if ((_e666 < 1.5)) {
        float _e670 = _group_0_binding_0_fs.OutputSize[1u];
        float _e674 = _group_0_binding_0_fs.OutputSize[0u];
        stepx = ((0.0009259259 * _e670) / _e674);
        stepy = 0.0009259259;
    }
    float _e677 = _group_0_binding_0_fs.dcscalemode;
    if ((_e677 == 0.0)) {
        float _e680 = SCREEN_SCALE_WITH_ZOOM[1u];
        float _e682 = stepx;
        stepx = (_e682 * (_e680 / 0.8297));
        float _e685 = SCREEN_SCALE_WITH_ZOOM[1u];
        float _e687 = stepy;
        stepy = (_e687 * (_e685 / 0.8297));
    }
    float _e690 = _group_0_binding_0_fs.dcscalemode;
    if ((_e690 > 1.5)) {
        float _e694 = _group_0_binding_0_fs.OutputSize[2u];
        stepx = _e694;
        float _e697 = _group_0_binding_0_fs.OutputSize[3u];
        stepy = _e697;
        float _e699 = _group_0_binding_0_fs.dcscalemode;
        if ((_e699 == 3.0)) {
            float _e702 = _group_0_binding_0_fs.masksize;
            float _e704 = stepx;
            stepx = (_e704 * max(_e702, 1.0));
            float _e707 = _group_0_binding_0_fs.masksize;
            float _e709 = stepy;
            stepy = (_e709 * max(_e707, 1.0));
        }
    }
    float _e712 = _group_0_binding_0_fs.decons;
    ds = _e712;
    float _e713 = stepx;
    dx = vec2(_e713, 0.0);
    float _e715 = stepy;
    dy = vec2(0.0, _e715);
    float _e718 = coord[0u];
    posx = ((2.0 * _e718) - 1.0);
    float _e722 = coord[1u];
    posy = ((2.0 * _e722) - 1.0);
    float _e726 = _group_0_binding_0_fs.dctypex;
    if ((_e726 > 0.025)) {
        float _e728 = posx;
        float _e730 = posx;
        float _e733 = _group_0_binding_0_fs.dctypex;
        posx = (sign(_e728) * pow(abs(_e730), (1.05 - _e733)));
        float _e737 = posx;
        vec2 _e738 = dx;
        dx = (_e738 * _e737);
    }
    float _e741 = _group_0_binding_0_fs.dctypey;
    if ((_e741 > 0.025)) {
        float _e743 = posy;
        float _e745 = posy;
        float _e748 = _group_0_binding_0_fs.dctypey;
        posy = (sign(_e743) * pow(abs(_e745), (1.05 - _e748)));
        float _e752 = posy;
        vec2 _e753 = dy;
        dy = (_e753 * _e752);
    }
    float _e756 = _group_0_binding_0_fs.deconrr;
    vec2 _e757 = dx;
    float _e760 = _group_0_binding_0_fs.deconrry;
    vec2 _e761 = dy;
    rc = ((_e757 * _e756) + (_e761 * _e760));
    float _e765 = _group_0_binding_0_fs.deconrg;
    vec2 _e766 = dx;
    float _e769 = _group_0_binding_0_fs.deconrgy;
    vec2 _e770 = dy;
    gc = ((_e766 * _e765) + (_e770 * _e769));
    float _e774 = _group_0_binding_0_fs.deconrb;
    vec2 _e775 = dx;
    float _e778 = _group_0_binding_0_fs.deconrby;
    vec2 _e779 = dy;
    bc = ((_e775 * _e774) + (_e779 * _e778));
    vec2 _e782 = coord;
    vec2 _e783 = rc;
    vec4 _e785 = texture(_group_0_binding_7_fs, vec2((_e782 + _e783)));
    r1_ = _e785.x;
    vec2 _e787 = coord;
    vec2 _e788 = gc;
    vec4 _e790 = texture(_group_0_binding_7_fs, vec2((_e787 + _e788)));
    g1_ = _e790.y;
    vec2 _e792 = coord;
    vec2 _e793 = bc;
    vec4 _e795 = texture(_group_0_binding_7_fs, vec2((_e792 + _e793)));
    b1_ = _e795.z;
    float _e797 = r1_;
    float _e798 = g1_;
    float _e799 = b1_;
    d = vec3(_e797, _e798, _e799);
    vec3 _e801 = c_1;
    vec3 _e802 = d;
    float _e803 = ds;
    c_1 = clamp(mix(_e801, _e802, vec3(_e803)), vec3(0.0), vec3(1.0));
    vec2 _e809 = bcoord;
    vec2 _e810 = rc;
    param_9 = (_e809 + _e810);
    vec4 _e812 = HSM_GetCroppedTexSample_u0028_s21_u003b_vf2_u003b(_group_0_binding_5_fs, param_9);
    r1_ = _e812.x;
    vec2 _e814 = bcoord;
    vec2 _e815 = gc;
    param_10 = (_e814 + _e815);
    vec4 _e817 = HSM_GetCroppedTexSample_u0028_s21_u003b_vf2_u003b(_group_0_binding_5_fs, param_10);
    g1_ = _e817.y;
    vec2 _e819 = bcoord;
    vec2 _e820 = bc;
    param_11 = (_e819 + _e820);
    vec4 _e822 = HSM_GetCroppedTexSample_u0028_s21_u003b_vf2_u003b(_group_0_binding_5_fs, param_11);
    b1_ = _e822.z;
    float _e824 = r1_;
    float _e825 = g1_;
    float _e826 = b1_;
    d = vec3(_e824, _e825, _e826);
    vec3 _e828 = b_1;
    vec3 _e829 = d;
    float _e830 = ds;
    vec3 _e833 = mix(_e828, _e829, vec3(min(_e830, 1.0)));
    g = _e833;
    b_1 = _e833;
    vec2 _e834 = bcoord;
    vec2 _e835 = rc;
    param_12 = (_e834 + _e835);
    vec4 _e837 = HSM_GetCroppedTexSample_u0028_s21_u003b_vf2_u003b(_group_0_binding_5_fs, param_12);
    r1_ = _e837.x;
    vec2 _e839 = bcoord;
    vec2 _e840 = gc;
    param_13 = (_e839 + _e840);
    vec4 _e842 = HSM_GetCroppedTexSample_u0028_s21_u003b_vf2_u003b(_group_0_binding_5_fs, param_13);
    g1_ = _e842.y;
    vec2 _e844 = bcoord;
    vec2 _e845 = bc;
    param_14 = (_e844 + _e845);
    vec4 _e847 = HSM_GetCroppedTexSample_u0028_s21_u003b_vf2_u003b(_group_0_binding_5_fs, param_14);
    b1_ = _e847.z;
    float _e849 = r1_;
    float _e850 = g1_;
    float _e851 = b1_;
    d = vec3(_e849, _e850, _e851);
    vec3 _e853 = g;
    vec3 _e854 = d;
    float _e855 = ds;
    g = mix(_e853, _e854, vec3(min(_e855, 1.0)));
    return;
}

float HSM_GetCornerMask_u0028_vf2_u003b_f1_u003b_f1_u003b_f1_u003b(inout vec2 in_coord_1, inout float screen_aspect, inout float corner_radius, inout float edge_sharpness) {
    vec2 new_coord = vec2(0.0);
    vec2 corner_distance = vec2(0.0);
    float distance_ = 0.0;
    vec2 _e647 = in_coord_1;
    vec2 _e648 = in_coord_1;
    float _e651 = screen_aspect;
    new_coord = (min(_e647, (vec2(1.0, 1.0) - _e648)) * vec2(_e651, 1.0));
    float _e654 = corner_radius;
    float _e656 = edge_sharpness;
    corner_distance = vec2(max((_e654 / 1000.0), ((1.0 - _e656) * 0.01)));
    vec2 _e661 = corner_distance;
    vec2 _e662 = new_coord;
    vec2 _e663 = corner_distance;
    new_coord = (_e661 - min(_e662, _e663));
    vec2 _e666 = new_coord;
    vec2 _e667 = new_coord;
    distance_ = sqrt(dot(_e666, _e667));
    float _e671 = corner_distance[0u];
    float _e672 = distance_;
    float _e674 = edge_sharpness;
    return clamp(((_e671 - _e672) * ((_e674 * 500.0) + 100.0)), 0.0, 1.0);
}

float HHLP_EasePowerOut_u0028_f1_u003b_f1_u003b(inout float x, inout float in_exponent) {
    float _e642 = x;
    x = (1.0 - max(0.0, min(_e642, 1.0)));
    float _e646 = x;
    float _e647 = in_exponent;
    return (1.0 - pow(_e646, _e647));
}

float HHLP_EasePowerIn_u0028_f1_u003b_f1_u003b(inout float x_1, inout float in_exponent_1) {
    float _e642 = x_1;
    x_1 = max(0.0, min(_e642, 1.0));
    float _e645 = x_1;
    float _e646 = in_exponent_1;
    return pow(_e645, _e646);
}

float HSM_GetRasterBloomScale_u0028_f1_u003b_f1_u003b_f1_u003b(inout float raster_bloom_overscan_mode, inout float raster_bloom_mult, inout float screen_avg_luma) {
    float neutral_range = 0.0;
    float bloom_scale = 0.0;
    float neutral_center = 0.0;
    float neutral_min = 0.0;
    float neutral_max = 0.0;
    float adjusted_luma = 0.0;
    float param_15 = 0.0;
    float param_16 = 0.0;
    float param_17 = 0.0;
    float param_18 = 0.0;
    bool phi_2267_ = false;
    float _e654 = _group_0_binding_0_fs.HSM_OVERSCAN_RASTER_BLOOM_NEUTRAL_RANGE;
    neutral_range = _e654;
    bloom_scale = 1.0;
    float _e656 = _group_0_binding_0_fs.HSM_OVERSCAN_RASTER_BLOOM_NEUTRAL_RANGE_CENTER;
    neutral_center = _e656;
    float _e657 = neutral_center;
    float _e658 = neutral_range;
    neutral_min = (_e657 - _e658);
    float _e660 = neutral_center;
    float _e661 = neutral_range;
    neutral_max = (_e660 + _e661);
    float _e663 = neutral_center;
    adjusted_luma = _e663;
    float _e664 = screen_avg_luma;
    float _e665 = neutral_range;
    bool _e667 = (_e664 < (0.5 - _e665));
    phi_2267_ = _e667;
    if (!(_e667)) {
        float _e669 = screen_avg_luma;
        float _e670 = neutral_range;
        phi_2267_ = (_e669 > (0.5 + _e670));
    }
    bool _e674 = phi_2267_;
    if (_e674) {
        float _e675 = screen_avg_luma;
        float _e676 = neutral_min;
        if ((_e675 < _e676)) {
            float _e678 = neutral_center;
            float _e679 = neutral_min;
            float _e680 = screen_avg_luma;
            param_15 = smoothstep(0.0, _e679, _e680);
            param_16 = 2.0;
            float _e682 = HHLP_EasePowerIn_u0028_f1_u003b_f1_u003b(param_15, param_16);
            adjusted_luma = (_e678 * _e682);
        }
        float _e684 = screen_avg_luma;
        float _e685 = neutral_max;
        if ((_e684 > _e685)) {
            float _e687 = neutral_center;
            float _e688 = neutral_center;
            float _e690 = neutral_max;
            float _e691 = screen_avg_luma;
            param_17 = smoothstep(_e690, 1.0, _e691);
            param_18 = 2.0;
            float _e693 = HHLP_EasePowerOut_u0028_f1_u003b_f1_u003b(param_17, param_18);
            adjusted_luma = (_e687 + ((1.0 - _e688) * _e693));
        }
    }
    float _e696 = raster_bloom_mult;
    float _e697 = raster_bloom_overscan_mode;
    float _e700 = adjusted_luma;
    bloom_scale = (1.0 + (_e696 * ((1.0 - (0.5 * _e697)) - _e700)));
    float _e704 = bloom_scale;
    return _e704;
}

vec2 HSM_ApplyRasterBloomOverscan_u0028_vf2_u003b_f1_u003b_f1_u003b_f1_u003b(inout vec2 in_coord_2, inout float raster_bloom_overscan_mode_1, inout float raster_bloom_mult_1, inout float screen_avg_luma_1) {
    vec2 ctr_coord_1 = vec2(0.0);
    float raster_bloom_factor = 0.0;
    float param_19 = 0.0;
    float param_20 = 0.0;
    float param_21 = 0.0;
    vec2 _e649 = in_coord_2;
    ctr_coord_1 = ((_e649 * 2.0) - vec2(1.0));
    float _e653 = raster_bloom_overscan_mode_1;
    param_19 = _e653;
    float _e654 = raster_bloom_mult_1;
    param_20 = _e654;
    float _e655 = screen_avg_luma_1;
    param_21 = _e655;
    float _e656 = HSM_GetRasterBloomScale_u0028_f1_u003b_f1_u003b_f1_u003b(param_19, param_20, param_21);
    raster_bloom_factor = _e656;
    float _e657 = raster_bloom_factor;
    vec2 _e659 = ctr_coord_1;
    ctr_coord_1 = (_e659 * vec2(_e657));
    vec2 _e661 = ctr_coord_1;
    return ((_e661 * 0.5) + vec2(0.5));
}

vec2 HSM_ApplyOverscan_u0028_vf2_u003b_f1_u003b_f1_u003b(inout vec2 in_coord_3, inout float overscan_x, inout float overscan_y) {
    vec2 ctr_coord_2 = vec2(0.0);
    vec2 _e644 = in_coord_3;
    ctr_coord_2 = ((_e644 * 2.0) - vec2(1.0));
    float _e648 = overscan_x;
    float _e649 = overscan_y;
    vec2 _e653 = ctr_coord_2;
    ctr_coord_2 = (_e653 / (vec2(_e648, _e649) + vec2(1.0)));
    vec2 _e655 = ctr_coord_2;
    return ((_e655 * 0.5) + vec2(0.5));
}

vec2 HSM_GetMirrorWrappedCoord_u0028_vf2_u003b(inout vec2 in_coord_4) {
    vec2 ctr_coord_3 = vec2(0.0);
    vec2 ctr_mirror_coord = vec2(0.0);
    float mirror_x = 0.0;
    float mirror_y = 0.0;
    bool phi_2018_ = false;
    vec2 _e645 = in_coord_4;
    ctr_coord_3 = (_e645 - vec2(0.5));
    float _e649 = ctr_coord_3[0u];
    bool _e651 = (abs(_e649) > 0.5);
    phi_2018_ = _e651;
    if (!(_e651)) {
        float _e654 = ctr_coord_3[1u];
        phi_2018_ = (abs(_e654) > 0.5);
    }
    bool _e658 = phi_2018_;
    if (_e658) {
        vec2 _e659 = ctr_coord_3;
        float _e660 = HSM_SCREEN_REFLECTION_SCALE;
        float _e665 = HSM_SCREEN_REFLECTION_POS_X;
        float _e666 = HSM_SCREEN_REFLECTION_POS_Y;
        in_coord_4 = (((_e659 / vec2(_e660)) + vec2(0.5)) + vec2(_e665, _e666));
    }
    vec2 _e669 = in_coord_4;
    vec2 _e670 = vec2(2.0);
    in_coord_4 = (_e669 - (floor((_e669 / _e670)) * _e670));
    vec2 _e675 = in_coord_4;
    ctr_mirror_coord = (_e675 - vec2(0.5));
    float _e679 = ctr_mirror_coord[0u];
    mirror_x = clamp((clamp((abs(_e679) - 0.5), 0.0, 1.0) * 100000.0), 0.0, 1.0);
    float _e686 = ctr_mirror_coord[1u];
    mirror_y = clamp((clamp((abs(_e686) - 0.5), 0.0, 1.0) * 100000.0), 0.0, 1.0);
    float _e693 = ctr_mirror_coord[0u];
    float _e694 = mirror_x;
    float _e697 = ctr_mirror_coord[0u];
    float _e701 = ctr_mirror_coord[0u];
    ctr_mirror_coord[0u] = (_e693 - (((_e694 * 2.0) * sign(_e697)) * (abs(_e701) - 0.5)));
    float _e708 = ctr_mirror_coord[1u];
    float _e709 = mirror_y;
    float _e712 = ctr_mirror_coord[1u];
    float _e716 = ctr_mirror_coord[1u];
    ctr_mirror_coord[1u] = (_e708 - (((_e709 * 2.0) * sign(_e712)) * (abs(_e716) - 0.5)));
    vec2 _e722 = ctr_mirror_coord;
    return (_e722 + vec2(0.5));
}

bool HHLP_IsOutsideCoordSpace_u0028_vf2_u003b(inout vec2 in_coord_5) {
    bool phi_1213_ = false;
    float _e642 = in_coord_5[0u];
    bool _e645 = (abs((_e642 - 0.5)) > 0.501);
    phi_1213_ = _e645;
    if (!(_e645)) {
        float _e648 = in_coord_5[1u];
        phi_1213_ = (abs((_e648 - 0.5)) > 0.501);
    }
    bool _e653 = phi_1213_;
    return _e653;
}

vec2 HSM_GetCrtPiCurvedCoord_u0028_vf2_u003b_vf2_u003b(inout vec2 in_coord_6, inout vec2 in_curvature) {
    vec2 barrelScale = vec2(0.0);
    float rsq = 0.0;
    float local_2 = 0.0;
    vec2 _e645 = in_curvature;
    in_curvature = (_e645 * 5.0);
    vec2 _e647 = in_curvature;
    barrelScale = (vec2(1.0) - (_e647 * 0.23));
    vec2 _e651 = in_coord_6;
    in_coord_6 = (_e651 - vec2(0.5, 0.5));
    float _e654 = in_coord_6[0u];
    float _e656 = in_coord_6[0u];
    float _e658 = HSM_CURVATURE_MODE;
    if ((_e658 == 2.0)) {
        local_2 = 0.0;
    } else {
        float _e661 = in_coord_6[1u];
        float _e663 = in_coord_6[1u];
        local_2 = (_e661 * _e663);
    }
    float _e665 = local_2;
    rsq = ((_e654 * _e656) + _e665);
    vec2 _e667 = in_coord_6;
    vec2 _e668 = in_curvature;
    float _e669 = rsq;
    vec2 _e672 = in_coord_6;
    in_coord_6 = (_e672 + (_e667 * (_e668 * _e669)));
    vec2 _e674 = barrelScale;
    vec2 _e675 = in_coord_6;
    in_coord_6 = (_e675 * _e674);
    vec2 _e677 = in_coord_6;
    in_coord_6 = (_e677 + vec2(0.5, 0.5));
    vec2 _e679 = in_coord_6;
    return _e679;
}

vec2 HSM_Get2DCurvedCoord_u0028_vf2_u003b_vf2_u003b(inout vec2 in_coord_7, inout vec2 curvature_values) {
    vec2 ctr_curved_coord = vec2(0.0);
    vec2 param_22 = vec2(0.0);
    vec2 param_23 = vec2(0.0);
    vec2 right_edge_curved_ctr_coord = vec2(0.0);
    vec2 param_24 = vec2(0.0);
    vec2 param_25 = vec2(0.0);
    vec2 bottom_edge_curved_ctr_coord = vec2(0.0);
    vec2 param_26 = vec2(0.0);
    vec2 param_27 = vec2(0.0);
    ctr_curved_coord = vec2(0.0, 0.0);
    vec2 _e651 = in_coord_7;
    param_22 = _e651;
    vec2 _e652 = curvature_values;
    param_23 = _e652;
    vec2 _e653 = HSM_GetCrtPiCurvedCoord_u0028_vf2_u003b_vf2_u003b(param_22, param_23);
    ctr_curved_coord = (_e653 - vec2(0.5));
    param_24 = vec2(1.0, 0.5);
    vec2 _e656 = curvature_values;
    param_25 = _e656;
    vec2 _e657 = HSM_GetCrtPiCurvedCoord_u0028_vf2_u003b_vf2_u003b(param_24, param_25);
    right_edge_curved_ctr_coord = (_e657 - vec2(0.5));
    float _e661 = ctr_curved_coord[0u];
    float _e664 = right_edge_curved_ctr_coord[0u];
    ctr_curved_coord[0u] = ((_e661 * 0.5) / _e664);
    param_26 = vec2(0.5, 1.0);
    vec2 _e667 = curvature_values;
    param_27 = _e667;
    vec2 _e668 = HSM_GetCrtPiCurvedCoord_u0028_vf2_u003b_vf2_u003b(param_26, param_27);
    bottom_edge_curved_ctr_coord = (_e668 - vec2(0.5));
    float _e672 = ctr_curved_coord[1u];
    float _e675 = bottom_edge_curved_ctr_coord[1u];
    ctr_curved_coord[1u] = ((_e672 * 0.5) / _e675);
    vec2 _e678 = ctr_curved_coord;
    return (_e678 + vec2(0.5));
}

vec2 HSM_GetCurvatureValues_u0028_f1_u003b(inout float screen_aspect_1) {
    vec2 curvature_values_1 = vec2(0.0);
    vec2 local_3 = vec2(0.0);
    float _e643 = screen_aspect_1;
    if ((_e643 < 1.0)) {
        float _e646 = _group_0_binding_0_fs.HSM_CURVATURE_2D_SCALE_SHORT_AXIS;
        float _e652 = _group_0_binding_0_fs.HSM_CURVATURE_2D_SCALE_LONG_AXIS;
        local_3 = vec2(((((2.0 * _e646) / 100.0) * 2.0) / 100.0), (((_e652 / 100.0) * 3.0) / 100.0));
    } else {
        float _e658 = _group_0_binding_0_fs.HSM_CURVATURE_2D_SCALE_LONG_AXIS;
        float _e663 = _group_0_binding_0_fs.HSM_CURVATURE_2D_SCALE_SHORT_AXIS;
        local_3 = vec2((((_e658 / 100.0) * 3.0) / 100.0), ((((2.0 * _e663) / 100.0) * 2.0) / 100.0));
    }
    vec2 _e669 = local_3;
    curvature_values_1 = _e669;
    vec2 _e670 = curvature_values_1;
    return _e670;
}

vec2 HSM_GetCurvedCoord_u0028_vf2_u003b_f1_u003b_f1_u003b(inout vec2 in_coord_8, inout float curvature_multiplier, inout float screen_aspect_2) {
    float epsilon = 0.0;
    vec2 adjusted_coord = vec2(0.0);
    float tilt_angle_y = 0.0;
    float tilt_angle_x = 0.0;
    float pin_inner_edge = 0.0;
    vec2 curved_coord = vec2(0.0);
    vec2 curvature_values_2 = vec2(0.0);
    float param_28 = 0.0;
    vec2 param_29 = vec2(0.0);
    vec2 param_30 = vec2(0.0);
    float _e653 = HSM_CURVATURE_MODE;
    float _e654 = CURVATURE_MODE_OFF;
    if ((_e653 == _e654)) {
        vec2 _e656 = in_coord_8;
        return _e656;
    }
    epsilon = 0.002;
    vec2 _e657 = in_coord_8;
    adjusted_coord = _e657;
    float _e658 = HSM_CURVATURE_3D_TILT_ANGLE_Y;
    tilt_angle_y = _e658;
    float _e659 = HSM_CURVATURE_3D_TILT_ANGLE_X;
    tilt_angle_x = _e659;
    pin_inner_edge = 0.0;
    curved_coord = vec2(0.0, 0.0);
    float _e660 = curvature_multiplier;
    float _e661 = screen_aspect_2;
    param_28 = _e661;
    vec2 _e662 = HSM_GetCurvatureValues_u0028_f1_u003b(param_28);
    curvature_values_2 = (_e662 * _e660);
    vec2 _e664 = adjusted_coord;
    param_29 = _e664;
    vec2 _e665 = curvature_values_2;
    param_30 = _e665;
    vec2 _e666 = HSM_Get2DCurvedCoord_u0028_vf2_u003b_vf2_u003b(param_29, param_30);
    curved_coord = _e666;
    vec2 _e667 = curved_coord;
    return _e667;
}

vec2 HSM_GetCRTShaderCurvedCoord_u0028_vf2_u003b(inout vec2 in_coord_9) {
    vec2 out_coord = vec2(0.0);
    vec2 param_31 = vec2(0.0);
    float param_32 = 0.0;
    float param_33 = 0.0;
    vec2 param_34 = vec2(0.0);
    vec2 tube_scale_ratio = vec2(0.0);
    vec2 param_35 = vec2(0.0);
    float param_36 = 0.0;
    float param_37 = 0.0;
    vec2 _e650 = in_coord_9;
    param_31 = _e650;
    param_32 = 1.0;
    float _e651 = SCREEN_ASPECT;
    param_33 = _e651;
    vec2 _e652 = HSM_GetCurvedCoord_u0028_vf2_u003b_f1_u003b_f1_u003b(param_31, param_32, param_33);
    out_coord = _e652;
    vec2 _e653 = out_coord;
    param_34 = _e653;
    bool _e654 = HHLP_IsOutsideCoordSpace_u0028_vf2_u003b(param_34);
    if (_e654) {
        vec2 _e655 = TUBE_SCALE;
        vec2 _e656 = SCREEN_SCALE;
        tube_scale_ratio = (_e655 / _e656);
        vec2 _e658 = out_coord;
        vec2 _e661 = tube_scale_ratio;
        out_coord = (((_e658 - vec2(0.5)) / _e661) + vec2(0.5));
    } else {
        float _e665 = HSM_CRT_CURVATURE_SCALE;
        if ((_e665 < 100.0)) {
            vec2 _e667 = in_coord_9;
            param_35 = _e667;
            float _e668 = HSM_CRT_CURVATURE_SCALE;
            param_36 = _e668;
            float _e669 = SCREEN_ASPECT;
            param_37 = _e669;
            vec2 _e670 = HSM_GetCurvedCoord_u0028_vf2_u003b_f1_u003b_f1_u003b(param_35, param_36, param_37);
            out_coord = _e670;
        }
    }
    vec2 _e671 = out_coord;
    return _e671;
}

vec2 HSM_GetCrtShaderFinalCoord_u0028_vf2_u003b_vf2_u003b_f1_u003b_vf2_u003b(inout vec2 screen_coord, inout vec2 screen_scale, inout float raster_bloom_avg_lum, inout vec2 screen_curved_coord) {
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
    vec2 _e654 = screen_coord;
    param_38 = _e654;
    vec2 _e655 = HSM_GetCRTShaderCurvedCoord_u0028_vf2_u003b(param_38);
    screen_curved_coord = _e655;
    vec2 _e656 = screen_curved_coord;
    param_39 = _e656;
    vec2 _e657 = HSM_GetMirrorWrappedCoord_u0028_vf2_u003b(param_39);
    screen_curved_coord_with_overscan_and_mirror = _e657;
    float _e659 = _group_0_binding_0_fs.HSM_OVERSCAN_AMOUNT;
    float _e662 = _group_0_binding_0_fs.HSM_OVERSCAN_X;
    float _e666 = _group_0_binding_0_fs.HSM_OVERSCAN_AMOUNT;
    float _e669 = _group_0_binding_0_fs.HSM_OVERSCAN_Y;
    vec2 _e672 = screen_curved_coord_with_overscan_and_mirror;
    param_40 = _e672;
    param_41 = ((_e659 / 100.0) + (_e662 / 100.0));
    param_42 = ((_e666 / 100.0) + (_e669 / 100.0));
    vec2 _e673 = HSM_ApplyOverscan_u0028_vf2_u003b_f1_u003b_f1_u003b(param_40, param_41, param_42);
    screen_curved_coord_with_overscan_and_mirror = _e673;
    float _e675 = _group_0_binding_0_fs.HSM_OVERSCAN_RASTER_BLOOM_ON;
    if ((_e675 > 0.5)) {
        float _e678 = _group_0_binding_0_fs.HSM_OVERSCAN_RASTER_BLOOM_AMOUNT;
        vec2 _e680 = screen_curved_coord_with_overscan_and_mirror;
        param_43 = _e680;
        float _e682 = _group_0_binding_0_fs.HSM_OVERSCAN_RASTER_BLOOM_MODE;
        param_44 = _e682;
        param_45 = (_e678 / 100.0);
        float _e683 = raster_bloom_avg_lum;
        param_46 = _e683;
        vec2 _e684 = HSM_ApplyRasterBloomOverscan_u0028_vf2_u003b_f1_u003b_f1_u003b_f1_u003b(param_43, param_44, param_45, param_46);
        screen_curved_coord_with_overscan_and_mirror = _e684;
    }
    vec2 _e685 = screen_curved_coord_with_overscan_and_mirror;
    return _e685;
}

bool HSM_GetUseFakeScanlines_u0028_() {
    float scane_axis_core_res = 0.0;
    bool phi_2174_ = false;
    bool phi_2175_ = false;
    bool phi_2176_ = false;
    float _e641 = USE_VERTICAL_SCANLINES;
    float _e643 = CROPPED_ROTATED_SIZE_WITH_RES_MULT[0u];
    float _e645 = USE_VERTICAL_SCANLINES;
    float _e648 = CROPPED_ROTATED_SIZE_WITH_RES_MULT[1u];
    scane_axis_core_res = ((_e641 * _e643) + ((1.0 - _e645) * _e648));
    float _e652 = _group_0_binding_0_fs.HSM_FAKE_SCANLINE_OPACITY;
    bool _e654 = ((_e652 / 100.0) > 0.001);
    phi_2176_ = _e654;
    if (_e654) {
        float _e656 = _group_0_binding_0_fs.HSM_FAKE_SCANLINE_MODE;
        bool _e657 = (_e656 == 1.0);
        phi_2175_ = _e657;
        if (!(_e657)) {
            float _e660 = _group_0_binding_0_fs.HSM_FAKE_SCANLINE_MODE;
            bool _e661 = (_e660 == 2.0);
            phi_2174_ = _e661;
            if (_e661) {
                float _e662 = scane_axis_core_res;
                float _e664 = _group_0_binding_0_fs.HSM_INTERLACE_TRIGGER_RES;
                phi_2174_ = (_e662 > _e664);
            }
            bool _e667 = phi_2174_;
            phi_2175_ = _e667;
        }
        bool _e669 = phi_2175_;
        phi_2176_ = _e669;
    }
    bool _e671 = phi_2176_;
    return _e671;
}

float HSM_GetNoScanlineMode_u0028_() {
    float scan_res = 0.0;
    bool phi_2198_ = false;
    bool phi_2212_ = false;
    bool phi_2213_ = false;
    float _e641 = USE_VERTICAL_SCANLINES;
    float _e644 = CROPPED_ROTATED_SIZE_WITH_RES_MULT[1u];
    float _e646 = USE_VERTICAL_SCANLINES;
    float _e648 = CROPPED_ROTATED_SIZE_WITH_RES_MULT[0u];
    scan_res = (((1.0 - _e641) * _e644) + (_e646 * _e648));
    float _e652 = _group_0_binding_0_fs.no_scanlines;
    bool _e653 = (_e652 > 0.5);
    phi_2198_ = _e653;
    if (!(_e653)) {
        bool _e655 = HSM_GetUseFakeScanlines_u0028_();
        phi_2198_ = _e655;
    }
    bool _e657 = phi_2198_;
    phi_2213_ = _e657;
    if (!(_e657)) {
        float _e660 = _group_0_binding_0_fs.HSM_INTERLACE_MODE;
        bool _e661 = (_e660 < 0.0);
        phi_2212_ = _e661;
        if (_e661) {
            float _e663 = _group_0_binding_0_fs.HSM_INTERLACE_TRIGGER_RES;
            float _e664 = scan_res;
            phi_2212_ = (_e663 <= _e664);
        }
        bool _e667 = phi_2212_;
        phi_2213_ = _e667;
    }
    bool _e669 = phi_2213_;
    return float((_e669 ? 1 : 0));
}

vec2 HSM_GetInverseScaledCoord_u0028_vf2_u003b_vf2_u003b(inout vec2 in_coord_10, inout vec2 in_scale) {
    vec2 middle = vec2(0.0);
    vec2 diff = vec2(0.0);
    vec2 screen_inverse_scale = vec2(0.0);
    vec2 scaled_coord = vec2(0.0);
    middle = vec2(0.49999, 0.49999);
    vec2 _e646 = in_coord_10;
    vec2 _e647 = middle;
    diff = (_e646 - _e647);
    vec2 _e649 = in_scale;
    screen_inverse_scale = (vec2(1.0) / _e649);
    vec2 _e652 = middle;
    vec2 _e653 = diff;
    vec2 _e654 = screen_inverse_scale;
    scaled_coord = (_e652 + (_e653 * _e654));
    vec2 _e657 = scaled_coord;
    return _e657;
}

vec2 HSM_GetCoordWithPositionOffset_u0028_vf2_u003b_vf2_u003b(inout vec2 in_coord_11, inout vec2 position_offset) {
    vec2 _e642 = in_coord_11;
    vec2 _e643 = position_offset;
    return (_e642 - _e643);
}

vec2 HSM_GetVTexCoordWithArgs_u0028_vf2_u003b_vf2_u003b_vf2_u003b(inout vec2 in_coord_12, inout vec2 in_scale_1, inout vec2 position_offset_1) {
    vec2 param_47 = vec2(0.0);
    vec2 param_48 = vec2(0.0);
    vec2 param_49 = vec2(0.0);
    vec2 param_50 = vec2(0.0);
    vec2 _e647 = in_coord_12;
    param_47 = _e647;
    vec2 _e648 = position_offset_1;
    param_48 = _e648;
    vec2 _e649 = HSM_GetCoordWithPositionOffset_u0028_vf2_u003b_vf2_u003b(param_47, param_48);
    param_49 = _e649;
    vec2 _e650 = in_scale_1;
    param_50 = _e650;
    vec2 _e651 = HSM_GetInverseScaledCoord_u0028_vf2_u003b_vf2_u003b(param_49, param_50);
    return _e651;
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
    float _e649 = num_columns;
    range_width = (1.0 / _e649);
    float _e651 = num_rows;
    range_height = (1.0 / _e651);
    float _e653 = row_index;
    zero_based_row_index = (_e653 - 1.0);
    float _e655 = column_index;
    zero_based_column_index = (_e655 - 1.0);
    out_sample_range = vec4(0.0, 0.0, 0.0, 0.0);
    float _e657 = zero_based_column_index;
    float _e658 = range_width;
    out_sample_range[0u] = (_e657 * _e658);
    float _e661 = zero_based_row_index;
    float _e662 = range_height;
    out_sample_range[1u] = (_e661 * _e662);
    float _e666 = out_sample_range[0u];
    float _e667 = range_width;
    out_sample_range[2u] = (_e666 + _e667);
    float _e671 = out_sample_range[1u];
    float _e672 = range_height;
    out_sample_range[3u] = (_e671 + _e672);
    vec4 _e675 = out_sample_range;
    return _e675;
}

vec2 HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(inout float column_index_1, inout float row_index_1) {
    float num_rows_1 = 0.0;
    float num_columns_1 = 0.0;
    float range_width_1 = 0.0;
    float range_height_1 = 0.0;
    vec4 sample_range = vec4(0.0);
    float param_51 = 0.0;
    float param_52 = 0.0;
    num_rows_1 = 8.0;
    num_columns_1 = 8.0;
    float _e649 = num_columns_1;
    range_width_1 = (1.0 / _e649);
    float _e651 = num_rows_1;
    range_height_1 = (1.0 / _e651);
    float _e653 = column_index_1;
    param_51 = _e653;
    float _e654 = row_index_1;
    param_52 = _e654;
    vec4 _e655 = HSM_GetCacheSampleRange_u0028_f1_u003b_f1_u003b(param_51, param_52);
    sample_range = _e655;
    float _e657 = sample_range[0u];
    float _e658 = range_width_1;
    float _e662 = sample_range[1u];
    float _e663 = range_height_1;
    return vec2((_e657 + (_e658 / 2.0)), (_e662 + (_e663 / 2.0)));
}

float HSM_GetScreenIndex_u0028_vf2_u003b(inout vec2 viewport_coord) {
    float out_index = 0.0;
    float output_aspect = 0.0;
    out_index = 1.0;
    float _e645 = _group_0_binding_0_fs.FinalViewportSize[0u];
    float _e648 = _group_0_binding_0_fs.FinalViewportSize[1u];
    output_aspect = (_e645 / _e648);
    float _e650 = HSM_DUALSCREEN_MODE;
    if ((_e650 == 0.0)) {
        out_index = 1.0;
    }
    float _e652 = HSM_DUALSCREEN_MODE;
    if ((_e652 == 1.0)) {
        float _e655 = viewport_coord[1u];
        float _e656 = HSM_DUALSCREEN_VIEWPORT_SPLIT_LOCATION;
        float _e657 = output_aspect;
        out_index = float(((_e655 < (0.5 + (_e656 / _e657))) ? 1 : 2));
    }
    float _e663 = HSM_DUALSCREEN_MODE;
    if ((_e663 == 2.0)) {
        float _e666 = viewport_coord[0u];
        float _e667 = HSM_DUALSCREEN_VIEWPORT_SPLIT_LOCATION;
        float _e668 = output_aspect;
        out_index = float(((_e666 < (0.5 + (_e667 / _e668))) ? 1 : 2));
    }
    float _e674 = out_index;
    return _e674;
}

vec2 HSM_GetViewportCoordWithFlip_u0028_vf2_u003b(inout vec2 viewport_coord_1) {
    vec2 out_coord_1 = vec2(0.0);
    vec2 _e642 = viewport_coord_1;
    out_coord_1 = _e642;
    float _e643 = HSM_FLIP_VIEWPORT_VERTICAL;
    if ((_e643 == -1.0)) {
        float _e646 = out_coord_1[1u];
        out_coord_1[1u] = (1.0 - _e646);
    }
    float _e649 = HSM_FLIP_VIEWPORT_HORIZONTAL;
    if ((_e649 == -1.0)) {
        float _e652 = out_coord_1[0u];
        out_coord_1[0u] = (1.0 - _e652);
    }
    vec2 _e655 = out_coord_1;
    return _e655;
}

vec2 HSM_GetViewportCoordWithZoomAndPan_u0028_vf2_u003b(inout vec2 viewport_coord_2) {
    vec2 out_coord_2 = vec2(0.0);
    vec2 param_53 = vec2(0.0);
    vec2 _e643 = viewport_coord_2;
    param_53 = _e643;
    vec2 _e644 = HSM_GetViewportCoordWithFlip_u0028_vf2_u003b(param_53);
    out_coord_2 = _e644;
    vec2 _e645 = out_coord_2;
    float _e648 = HSM_VIEWPORT_ZOOM;
    out_coord_2 = (((_e645 - vec2(0.5)) / vec2(_e648)) + vec2(0.5));
    float _e653 = HSM_VIEWPORT_POSITION_X;
    float _e655 = out_coord_2[0u];
    out_coord_2[0u] = (_e655 + _e653);
    float _e658 = HSM_VIEWPORT_POSITION_Y;
    float _e660 = out_coord_2[1u];
    out_coord_2[1u] = (_e660 - _e658);
    vec2 _e663 = out_coord_2;
    return _e663;
}

vec4 HSM_UpdateGlobalScreenValuesFromCache_u0028_s21_u003b_vf2_u003b(highp sampler2D in_cache_pass, inout vec2 vTexCoord_1) {
    float output_aspect_1 = 0.0;
    vec2 flipped_viewport_coord = vec2(0.0);
    vec2 param_55 = vec2(0.0);
    vec2 param_56 = vec2(0.0);
    vec2 sample_coord_1 = vec2(0.0);
    vec4 texture_sample = vec4(0.0);
    float param_57 = 0.0;
    float param_58 = 0.0;
    float res_mult_size_sum = 0.0;
    float res_mult_size2_sum = 0.0;
    float param_59 = 0.0;
    float param_60 = 0.0;
    float param_61 = 0.0;
    float param_62 = 0.0;
    float param_63 = 0.0;
    float param_64 = 0.0;
    float param_65 = 0.0;
    float param_66 = 0.0;
    float param_67 = 0.0;
    float param_68 = 0.0;
    float param_69 = 0.0;
    float param_70 = 0.0;
    float param_71 = 0.0;
    float param_72 = 0.0;
    float param_73 = 0.0;
    float param_74 = 0.0;
    float param_75 = 0.0;
    float param_76 = 0.0;
    float param_77 = 0.0;
    float param_78 = 0.0;
    float param_79 = 0.0;
    float param_80 = 0.0;
    float param_81 = 0.0;
    float param_82 = 0.0;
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
    vec2 param_103 = vec2(0.0);
    vec2 param_104 = vec2(0.0);
    vec2 param_105 = vec2(0.0);
    vec2 param_106 = vec2(0.0);
    vec2 param_107 = vec2(0.0);
    vec2 param_108 = vec2(0.0);
    vec2 param_109 = vec2(0.0);
    vec2 param_110 = vec2(0.0);
    vec2 param_111 = vec2(0.0);
    float _e708 = _group_0_binding_0_fs.FinalViewportSize[0u];
    float _e711 = _group_0_binding_0_fs.FinalViewportSize[1u];
    output_aspect_1 = (_e708 / _e711);
    vec2 _e713 = vTexCoord_1;
    param_55 = _e713;
    vec2 _e714 = HSM_GetViewportCoordWithZoomAndPan_u0028_vf2_u003b(param_55);
    flipped_viewport_coord = _e714;
    vec2 _e715 = flipped_viewport_coord;
    param_56 = _e715;
    float _e716 = HSM_GetScreenIndex_u0028_vf2_u003b(param_56);
    SCREEN_INDEX = _e716;
    sample_coord_1 = vec2(0.0, 0.0);
    texture_sample = vec4(0.0, 0.0, 0.0, 0.0);
    param_57 = 1.0;
    param_58 = 1.0;
    vec2 _e717 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_57, param_58);
    sample_coord_1 = _e717;
    vec2 _e718 = sample_coord_1;
    vec4 _e719 = texture(in_cache_pass, vec2(_e718));
    texture_sample = _e719;
    float _e721 = texture_sample[3u];
    AVERAGE_LUMA = _e721;
    float _e723 = texture_sample[0u];
    SAMPLING_SCANLINE_DIR_MULT = _e723;
    float _e725 = texture_sample[1u];
    SAMPLING_OPPOSITE_DIR_MULT = _e725;
    res_mult_size_sum = 0.0;
    res_mult_size2_sum = 0.0;
    float _e726 = SCREEN_INDEX;
    if ((_e726 == 1.0)) {
        param_59 = 2.0;
        param_60 = 1.0;
        vec2 _e728 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_59, param_60);
        sample_coord_1 = _e728;
        vec2 _e729 = sample_coord_1;
        vec4 _e730 = texture(in_cache_pass, vec2(_e729));
        texture_sample = _e730;
        float _e732 = texture_sample[0u];
        SCREEN_ASPECT = _e732;
        vec4 _e733 = texture_sample;
        SCREEN_SCALE = _e733.zw;
        param_61 = 3.0;
        param_62 = 1.0;
        vec2 _e735 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_61, param_62);
        sample_coord_1 = _e735;
        vec2 _e736 = sample_coord_1;
        vec4 _e737 = texture(in_cache_pass, vec2(_e736));
        texture_sample = _e737;
        vec4 _e738 = texture_sample;
        TUBE_SCALE = _e738.xy;
        vec4 _e740 = texture_sample;
        SCREEN_POS_OFFSET = _e740.zw;
        param_63 = 3.0;
        param_64 = 4.0;
        vec2 _e742 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_63, param_64);
        sample_coord_1 = _e742;
        vec2 _e743 = sample_coord_1;
        vec4 _e744 = texture(in_cache_pass, vec2(_e743));
        texture_sample = _e744;
        vec4 _e745 = texture_sample;
        TUBE_DIFFUSE_SCALE = _e745.xy;
        float _e748 = TUBE_DIFFUSE_SCALE[0u];
        float _e750 = TUBE_DIFFUSE_SCALE[1u];
        float _e752 = output_aspect_1;
        TUBE_DIFFUSE_ASPECT = ((_e748 / _e750) * _e752);
        param_65 = 4.0;
        param_66 = 1.0;
        vec2 _e754 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_65, param_66);
        sample_coord_1 = _e754;
        vec2 _e755 = sample_coord_1;
        vec4 _e756 = texture(in_cache_pass, vec2(_e755));
        texture_sample = _e756;
        vec4 _e757 = texture_sample;
        CROPPED_ROTATED_SIZE_WITH_RES_MULT = _e757.xy;
        float _e760 = CROPPED_ROTATED_SIZE_WITH_RES_MULT[0u];
        float _e762 = CROPPED_ROTATED_SIZE_WITH_RES_MULT[1u];
        res_mult_size_sum = (_e760 + _e762);
        vec4 _e764 = texture_sample;
        ROTATED_CORE_PREPPED_SIZE = _e764.zw;
        param_67 = 1.0;
        param_68 = 2.0;
        vec2 _e766 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_67, param_68);
        sample_coord_1 = _e766;
        vec2 _e767 = sample_coord_1;
        vec4 _e768 = texture(in_cache_pass, vec2(_e767));
        texture_sample = _e768;
        vec4 _e769 = texture_sample;
        CROPPED_ROTATED_SIZE = _e769.xy;
        vec4 _e771 = texture_sample;
        SAMPLE_AREA_START_PIXEL_COORD = _e771.zw;
        param_69 = 4.0;
        param_70 = 4.0;
        vec2 _e773 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_69, param_70);
        sample_coord_1 = _e773;
        vec2 _e774 = sample_coord_1;
        vec4 _e775 = texture(in_cache_pass, vec2(_e774));
        texture_sample = _e775;
        vec4 _e776 = texture_sample;
        SCREEN_SIZE = _e776.xy;
    }
    float _e778 = SCREEN_INDEX;
    if ((_e778 == 2.0)) {
        param_71 = 2.0;
        param_72 = 2.0;
        vec2 _e780 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_71, param_72);
        sample_coord_1 = _e780;
        vec2 _e781 = sample_coord_1;
        vec4 _e782 = texture(in_cache_pass, vec2(_e781));
        texture_sample = _e782;
        float _e784 = texture_sample[0u];
        SCREEN_ASPECT = _e784;
        vec4 _e785 = texture_sample;
        SCREEN_SCALE = _e785.yz;
        param_73 = 3.0;
        param_74 = 2.0;
        vec2 _e787 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_73, param_74);
        sample_coord_1 = _e787;
        vec2 _e788 = sample_coord_1;
        vec4 _e789 = texture(in_cache_pass, vec2(_e788));
        texture_sample = _e789;
        vec4 _e790 = texture_sample;
        TUBE_SCALE = _e790.xy;
        vec4 _e792 = texture_sample;
        SCREEN_POS_OFFSET = _e792.zw;
        param_75 = 3.0;
        param_76 = 4.0;
        vec2 _e794 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_75, param_76);
        sample_coord_1 = _e794;
        vec2 _e795 = sample_coord_1;
        vec4 _e796 = texture(in_cache_pass, vec2(_e795));
        texture_sample = _e796;
        vec4 _e797 = texture_sample;
        TUBE_DIFFUSE_SCALE = _e797.zw;
        float _e800 = TUBE_DIFFUSE_SCALE[0u];
        float _e802 = TUBE_DIFFUSE_SCALE[1u];
        float _e804 = output_aspect_1;
        TUBE_DIFFUSE_ASPECT = ((_e800 / _e802) * _e804);
        param_77 = 4.0;
        param_78 = 2.0;
        vec2 _e806 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_77, param_78);
        sample_coord_1 = _e806;
        vec2 _e807 = sample_coord_1;
        vec4 _e808 = texture(in_cache_pass, vec2(_e807));
        texture_sample = _e808;
        vec4 _e809 = texture_sample;
        CROPPED_ROTATED_SIZE_WITH_RES_MULT = _e809.xy;
        float _e812 = CROPPED_ROTATED_SIZE_WITH_RES_MULT[0u];
        float _e814 = CROPPED_ROTATED_SIZE_WITH_RES_MULT[1u];
        res_mult_size2_sum = (_e812 + _e814);
        param_79 = 1.0;
        param_80 = 3.0;
        vec2 _e816 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_79, param_80);
        sample_coord_1 = _e816;
        vec2 _e817 = sample_coord_1;
        vec4 _e818 = texture(in_cache_pass, vec2(_e817));
        texture_sample = _e818;
        vec4 _e819 = texture_sample;
        CROPPED_ROTATED_SIZE = _e819.xy;
        vec4 _e821 = texture_sample;
        SAMPLE_AREA_START_PIXEL_COORD = _e821.zw;
        param_81 = 4.0;
        param_82 = 4.0;
        vec2 _e823 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_81, param_82);
        sample_coord_1 = _e823;
        vec2 _e824 = sample_coord_1;
        vec4 _e825 = texture(in_cache_pass, vec2(_e824));
        texture_sample = _e825;
        vec4 _e826 = texture_sample;
        SCREEN_SIZE = _e826.zw;
    }
    param_83 = 3.0;
    param_84 = 1.0;
    vec2 _e828 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_83, param_84);
    sample_coord_1 = _e828;
    vec2 _e829 = sample_coord_1;
    vec4 _e830 = texture(in_cache_pass, vec2(_e829));
    texture_sample = _e830;
    vec4 _e831 = texture_sample;
    SCREEN_POS_OFFSET_1ST_SCREEN = _e831.zw;
    param_85 = 3.0;
    param_86 = 4.0;
    vec2 _e833 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_85, param_86);
    sample_coord_1 = _e833;
    vec2 _e834 = sample_coord_1;
    vec4 _e835 = texture(in_cache_pass, vec2(_e834));
    texture_sample = _e835;
    vec4 _e836 = texture_sample;
    TUBE_DIFFUSE_SCALE_1ST_SCREEN = _e836.xy;
    param_87 = 3.0;
    param_88 = 2.0;
    vec2 _e838 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_87, param_88);
    sample_coord_1 = _e838;
    vec2 _e839 = sample_coord_1;
    vec4 _e840 = texture(in_cache_pass, vec2(_e839));
    texture_sample = _e840;
    vec4 _e841 = texture_sample;
    SCREEN_POS_OFFSET_2ND_SCREEN = _e841.zw;
    param_89 = 3.0;
    param_90 = 4.0;
    vec2 _e843 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_89, param_90);
    sample_coord_1 = _e843;
    vec2 _e844 = sample_coord_1;
    vec4 _e845 = texture(in_cache_pass, vec2(_e844));
    texture_sample = _e845;
    vec4 _e846 = texture_sample;
    TUBE_DIFFUSE_SCALE_2ND_SCREEN = _e846.zw;
    param_91 = 2.0;
    param_92 = 3.0;
    vec2 _e848 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_91, param_92);
    sample_coord_1 = _e848;
    vec2 _e849 = sample_coord_1;
    vec4 _e850 = texture(in_cache_pass, vec2(_e849));
    texture_sample = _e850;
    vec4 _e851 = texture_sample;
    CORE_SIZE = _e851.xy;
    vec4 _e853 = texture_sample;
    ROTATED_CORE_ORIGINAL_SIZE = _e853.zw;
    param_93 = 3.0;
    param_94 = 3.0;
    vec2 _e855 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_93, param_94);
    sample_coord_1 = _e855;
    vec2 _e856 = sample_coord_1;
    vec4 _e857 = texture(in_cache_pass, vec2(_e856));
    texture_sample = _e857;
    vec4 _e858 = texture_sample;
    VIEWPORT_SCALE = _e858.xy;
    vec4 _e860 = texture_sample;
    VIEWPORT_POS = _e860.zw;
    param_95 = 4.0;
    param_96 = 3.0;
    vec2 _e862 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_95, param_96);
    sample_coord_1 = _e862;
    vec2 _e863 = sample_coord_1;
    vec4 _e864 = texture(in_cache_pass, vec2(_e863));
    texture_sample = _e864;
    vec4 _e865 = texture_sample;
    SCREEN_SCALE_2ND_SCREEN = _e865.xy;
    vec4 _e867 = texture_sample;
    SCREEN_POS_OFFSET_2ND_SCREEN = _e867.zw;
    param_97 = 1.0;
    param_98 = 4.0;
    vec2 _e869 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_97, param_98);
    sample_coord_1 = _e869;
    vec2 _e870 = sample_coord_1;
    vec4 _e871 = texture(in_cache_pass, vec2(_e870));
    texture_sample = _e871;
    float _e873 = texture_sample[1u];
    CURRENT_FRAME_FROM_CACHE_INFO = _e873;
    vec4 _e874 = texture_sample;
    ROTATED_DEREZED_SIZE = _e874.zw;
    param_99 = 2.0;
    param_100 = 4.0;
    vec2 _e876 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_99, param_100);
    sample_coord_1 = _e876;
    vec2 _e877 = sample_coord_1;
    vec4 _e878 = texture(in_cache_pass, vec2(_e877));
    texture_sample = _e878;
    float _e880 = texture_sample[0u];
    NEGATIVE_CROP_EXPAND_MULTIPLIER = _e880;
    float _e882 = texture_sample[1u];
    MAX_NEGATIVE_CROP = _e882;
    float _e884 = texture_sample[2u];
    USE_VERTICAL_SCANLINES = _e884;
    param_101 = 8.0;
    param_102 = 8.0;
    vec2 _e885 = HSM_GetCacheSampleCoord_u0028_f1_u003b_f1_u003b(param_101, param_102);
    sample_coord_1 = _e885;
    vec2 _e886 = sample_coord_1;
    vec4 _e887 = texture(in_cache_pass, vec2(_e886));
    texture_sample = _e887;
    float _e889 = texture_sample[0u];
    CACHE_INFO_CHANGED = ((_e889 > 0.5) ? true : false);
    vec2 _e892 = SCREEN_SCALE;
    float _e893 = HSM_VIEWPORT_ZOOM;
    SCREEN_SCALE_WITH_ZOOM = (_e892 * _e893);
    vec2 _e895 = flipped_viewport_coord;
    param_103 = _e895;
    vec2 _e896 = SCREEN_SCALE;
    param_104 = _e896;
    vec2 _e897 = SCREEN_POS_OFFSET;
    param_105 = _e897;
    vec2 _e898 = HSM_GetVTexCoordWithArgs_u0028_vf2_u003b_vf2_u003b_vf2_u003b(param_103, param_104, param_105);
    SCREEN_COORD = _e898;
    vec2 _e899 = flipped_viewport_coord;
    param_106 = _e899;
    vec2 _e900 = TUBE_DIFFUSE_SCALE;
    param_107 = _e900;
    vec2 _e901 = SCREEN_POS_OFFSET;
    param_108 = _e901;
    vec2 _e902 = HSM_GetVTexCoordWithArgs_u0028_vf2_u003b_vf2_u003b_vf2_u003b(param_106, param_107, param_108);
    TUBE_DIFFUSE_COORD = _e902;
    vec2 _e903 = SCREEN_POS_OFFSET_1ST_SCREEN;
    vec2 _e904 = SCREEN_POS_OFFSET_2ND_SCREEN;
    vec2 _e908 = flipped_viewport_coord;
    param_109 = _e908;
    vec2 _e909 = TUBE_DIFFUSE_SCALE_1ST_SCREEN;
    param_110 = _e909;
    param_111 = ((_e903 + _e904) / vec2(2.0));
    vec2 _e910 = HSM_GetVTexCoordWithArgs_u0028_vf2_u003b_vf2_u003b_vf2_u003b(param_109, param_110, param_111);
    TUBE_DIFFUSE_COORD_MIXED_POS = _e910;
    return vec4(0.0, 0.0, 0.0, 0.0);
}

void main_1() {
    float local_4 = 0.0;
    vec2 viewportCoordTransformed = vec2(0.0);
    vec2 param_112 = vec2(0.0);
    vec2 param_113 = vec2(0.0);
    vec2 SourceSize = vec2(0.0);
    float TATE = 0.0;
    vec2 cache_bounds_coord = vec2(0.0);
    vec2 param_114 = vec2(0.0);
    float no_scanlines = 0.0;
    float gamma_in = 0.0;
    float intera = 0.0;
    bool interb = false;
    bool notate = false;
    vec2 pos1_ = vec2(0.0);
    float raster_bloom_avg_lum_1 = 0.0;
    vec2 screen_curved_coord_1 = vec2(0.0);
    vec2 screen_curved_coord_with_overscan_and_mirror_1 = vec2(0.0);
    vec2 param_115 = vec2(0.0);
    vec2 param_116 = vec2(0.0);
    float param_117 = 0.0;
    vec2 param_118 = vec2(0.0);
    vec2 pos_3 = vec2(0.0);
    vec3 color = vec3(0.0);
    vec3 Bloom = vec3(0.0);
    vec2 param_119 = vec2(0.0);
    vec3 Glow = vec3(0.0);
    vec2 param_120 = vec2(0.0);
    float screen_mask = 0.0;
    vec2 param_121 = vec2(0.0);
    float param_122 = 0.0;
    float param_123 = 0.0;
    float param_124 = 0.0;
    bool is_inside_screen = false;
    vec3 param_125 = vec3(0.0);
    vec3 param_126 = vec3(0.0);
    vec3 param_127 = vec3(0.0);
    vec2 param_128 = vec2(0.0);
    vec2 param_129 = vec2(0.0);
    float cm = 0.0;
    float param_130 = 0.0;
    float mx1_ = 0.0;
    float colmx = 0.0;
    float w3_ = 0.0;
    vec2 dx_1 = vec2(0.0);
    float mx0_ = 0.0;
    float mx2_ = 0.0;
    float mxg = 0.0;
    float mx_1 = 0.0;
    float mb_1 = 0.0;
    vec3 one_1 = vec3(0.0);
    vec3 orig1_ = vec3(0.0);
    vec3 cmask = vec3(0.0);
    vec3 cmask1_ = vec3(0.0);
    vec3 cmask2_ = vec3(0.0);
    float mwidths[14] = float[14](0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    float mwidth = 0.0;
    float mask_compensate = 0.0;
    vec2 maskcoord = vec2(0.0);
    vec2 scoord = vec2(0.0);
    float swidth_1 = 0.0;
    bool zoomed = false;
    float mscale = 0.0;
    vec2 maskcoord0_ = vec2(0.0);
    float mwidth1_ = 0.0;
    float stagg_lvl = 0.0;
    float next_line = 0.0;
    vec2 param_131 = vec2(0.0);
    float param_132 = 0.0;
    float param_133 = 0.0;
    float mlerp = 0.0;
    float mcoord = 0.0;
    vec2 param_134 = vec2(0.0);
    float param_135 = 0.0;
    float param_136 = 0.0;
    vec2 param_137 = vec2(0.0);
    float param_138 = 0.0;
    float param_139 = 0.0;
    float smask = 0.0;
    float sm_offset = 0.0;
    bool bsm_offset = false;
    vec2 param_140 = vec2(0.0);
    float param_141 = 0.0;
    float param_142 = 0.0;
    float maxbl = 0.0;
    vec3 param_143 = vec3(0.0);
    float param_144 = 0.0;
    float dark_compensate = 0.0;
    float bb = 0.0;
    vec3 Ref = vec3(0.0);
    vec2 param_145 = vec2(0.0);
    float maxb = 0.0;
    vec2 param_146 = vec2(0.0);
    vec3 Bloom1_ = vec3(0.0);
    vec3 bcmask = vec3(0.0);
    vec3 hcmask = vec3(0.0);
    vec3 param_147 = vec3(0.0);
    float param_148 = 0.0;
    vec3 param_149 = vec3(0.0);
    float param_150 = 0.0;
    float mbl = 0.0;
    vec3 param_151 = vec3(0.0);
    float param_152 = 0.0;
    float w = 0.0;
    vec3 orig2_ = vec3(0.0);
    vec3 param_153 = vec3(0.0);
    float param_154 = 0.0;
    vec3 param_155 = vec3(0.0);
    float param_156 = 0.0;
    float rc_1 = 0.0;
    float noise_res = 0.0;
    float local_5 = 0.0;
    vec3 noise0_ = vec3(0.0);
    vec3 param_157 = vec3(0.0);
    float adjusted_bardir = 0.0;
    float local_6 = 0.0;
    float param_158 = 0.0;
    vec4 param_159 = vec4(0.0);
    float param_160 = 0.0;
    bool phi_3624_ = false;
    bool phi_3698_ = false;
    bool phi_3725_ = false;
    bool phi_4018_ = false;
    bool phi_4074_ = false;
    bool phi_4081_ = false;
    bool phi_4088_ = false;
    bool phi_4095_ = false;
    bool phi_4102_ = false;
    bool phi_4777_ = false;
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
    float _e759 = _group_0_binding_0_fs.HSM_RESOLUTION_DEBUG_ON;
    HSM_RESOLUTION_DEBUG_ON = _e759;
    float _e761 = _group_0_binding_0_fs.HSM_GLOBAL_GRAPHICS_BRIGHTNESS;
    HSM_GLOBAL_GRAPHICS_BRIGHTNESS = (_e761 / 100.0);
    float _e764 = _group_0_binding_0_fs.HSM_STATIC_LAYERS_GAMMA;
    HSM_STATIC_LAYERS_GAMMA = _e764;
    float _e766 = _group_0_binding_0_fs.HSM_AMBIENT_LIGHTING_OPACITY;
    HSM_AMBIENT_LIGHTING_OPACITY = (_e766 / 100.0);
    float _e769 = _group_0_binding_0_fs.HSM_AMBIENT1_OPACITY;
    float _e772 = _group_0_binding_0_fs.HSM_AMBIENT_LIGHTING_OPACITY;
    HSM_AMBIENT1_OPACITY = (((_e769 / 100.0) * _e772) / 100.0);
    float _e776 = _group_0_binding_0_fs.HSM_AMBIENT2_OPACITY;
    float _e779 = _group_0_binding_0_fs.HSM_AMBIENT_LIGHTING_OPACITY;
    HSM_AMBIENT2_OPACITY = (((_e776 / 100.0) * _e779) / 100.0);
    float _e783 = _group_0_binding_0_fs.HSM_AMBIENT_LIGHTING_SWAP_IMAGE_MODE;
    HSM_AMBIENT_LIGHTING_SWAP_IMAGE_MODE = _e783;
    float _e785 = _group_0_binding_0_fs.HSM_SINDEN_BORDER_ON;
    HSM_SINDEN_BORDER_ON = _e785;
    float _e787 = _group_0_binding_0_fs.HSM_SINDEN_BORDER_BRIGHTNESS;
    HSM_SINDEN_BORDER_BRIGHTNESS = (_e787 / 100.0);
    float _e790 = _group_0_binding_0_fs.HSM_SINDEN_BORDER_THICKNESS;
    HSM_SINDEN_BORDER_THICKNESS = (_e790 / 100.0);
    float _e793 = _group_0_binding_0_fs.HSM_SINDEN_BORDER_EMPTY_TUBE_COMPENSATION;
    HSM_SINDEN_BORDER_EMPTY_TUBE_COMPENSATION = _e793;
    float _e795 = _group_0_binding_0_fs.HSM_VIEWPORT_ZOOM;
    HSM_VIEWPORT_ZOOM = (_e795 / 100.0);
    float _e798 = _group_0_binding_0_fs.HSM_VIEWPORT_ZOOM_MASK;
    HSM_VIEWPORT_ZOOM_MASK = _e798;
    float _e800 = _group_0_binding_0_fs.HSM_VIEWPORT_POSITION_X;
    HSM_VIEWPORT_POSITION_X = ((-1.0 * _e800) / 1000.0);
    float _e804 = _group_0_binding_0_fs.HSM_VIEWPORT_POSITION_Y;
    HSM_VIEWPORT_POSITION_Y = ((-1.0 * _e804) / 1000.0);
    float _e808 = _group_0_binding_0_fs.HSM_FLIP_VIEWPORT_VERTICAL;
    HSM_FLIP_VIEWPORT_VERTICAL = -(((_e808 * 2.0) - 1.0));
    float _e813 = _group_0_binding_0_fs.HSM_FLIP_VIEWPORT_HORIZONTAL;
    HSM_FLIP_VIEWPORT_HORIZONTAL = -(((_e813 * 2.0) - 1.0));
    float _e818 = _group_0_binding_0_fs.HSM_FLIP_CORE_VERTICAL;
    HSM_FLIP_CORE_VERTICAL = -(((_e818 * 2.0) - 1.0));
    float _e823 = _group_0_binding_0_fs.HSM_FLIP_CORE_HORIZONTAL;
    HSM_FLIP_CORE_HORIZONTAL = -(((_e823 * 2.0) - 1.0));
    float _e828 = _group_0_binding_0_fs.HSM_ROTATE_CORE_IMAGE;
    HSM_ROTATE_CORE_IMAGE = _e828;
    float _e830 = _group_0_binding_0_fs.HSM_ASPECT_RATIO_ORIENTATION;
    HSM_ASPECT_RATIO_ORIENTATION = _e830;
    float _e832 = _group_0_binding_0_fs.HSM_ASPECT_RATIO_MODE;
    HSM_ASPECT_RATIO_MODE = _e832;
    float _e834 = _group_0_binding_0_fs.HSM_ASPECT_RATIO_EXPLICIT;
    HSM_ASPECT_RATIO_EXPLICIT = _e834;
    float _e836 = _group_0_binding_0_fs.HSM_VERTICAL_PRESET;
    HSM_VERTICAL_PRESET = _e836;
    float _e838 = _group_0_binding_0_fs.HSM_INT_SCALE_MAX_HEIGHT;
    HSM_INT_SCALE_MAX_HEIGHT = (_e838 / 100.0);
    float _e841 = _group_0_binding_0_fs.HSM_NON_INTEGER_SCALE;
    HSM_NON_INTEGER_SCALE = (_e841 / 100.0);
    float _e844 = _group_0_binding_0_fs.HSM_USE_PHYSICAL_SIZE_FOR_NON_INTEGER;
    HSM_USE_PHYSICAL_SIZE_FOR_NON_INTEGER = _e844;
    float _e846 = _group_0_binding_0_fs.HSM_PHYSICAL_MONITOR_ASPECT_RATIO;
    HSM_PHYSICAL_MONITOR_ASPECT_RATIO = _e846;
    float _e848 = _group_0_binding_0_fs.HSM_PHYSICAL_MONITOR_DIAGONAL_SIZE;
    HSM_PHYSICAL_MONITOR_DIAGONAL_SIZE = _e848;
    float _e850 = _group_0_binding_0_fs.HSM_PHYSICAL_SIM_TUBE_DIAGONAL_SIZE;
    HSM_PHYSICAL_SIM_TUBE_DIAGONAL_SIZE = _e850;
    float _e852 = _group_0_binding_0_fs.HSM_USE_IMAGE_FOR_PLACEMENT;
    HSM_USE_IMAGE_FOR_PLACEMENT = _e852;
    float _e854 = _group_0_binding_0_fs.HSM_PLACEMENT_IMAGE_USE_HORIZONTAL;
    HSM_PLACEMENT_IMAGE_USE_HORIZONTAL = _e854;
    float _e856 = _group_0_binding_0_fs.HSM_PLACEMENT_IMAGE_MODE;
    HSM_PLACEMENT_IMAGE_MODE = _e856;
    float _e858 = _group_0_binding_0_fs.HSM_NON_INTEGER_SCALE_OFFSET;
    HSM_NON_INTEGER_SCALE_OFFSET = (_e858 / 100.0);
    float _e861 = _group_0_binding_0_fs.HSM_USE_SNAP_TO_CLOSEST_INT_SCALE;
    HSM_USE_SNAP_TO_CLOSEST_INT_SCALE = _e861;
    float _e862 = HSM_USE_SNAP_TO_CLOSEST_INT_SCALE;
    if ((_e862 > 0.5)) {
        float _e865 = _group_0_binding_0_fs.HSM_SNAP_TO_CLOSEST_INT_SCALE_TOLERANCE;
        local_4 = (_e865 / 100.0);
    } else {
        local_4 = 0.0;
    }
    float _e867 = local_4;
    HSM_SNAP_TO_CLOSEST_INT_SCALE_TOLERANCE = _e867;
    float _e869 = _group_0_binding_0_fs.HSM_SCREEN_POSITION_X;
    HSM_SCREEN_POSITION_X = (_e869 / 1000.0);
    float _e872 = _group_0_binding_0_fs.HSM_SCREEN_POSITION_Y;
    HSM_SCREEN_POSITION_Y = ((-1.0 * _e872) / 1000.0);
    float _e876 = _group_0_binding_0_fs.HSM_CROP_MODE;
    HSM_CROP_MODE = _e876;
    float _e878 = _group_0_binding_0_fs.HSM_CROP_PERCENT_ZOOM;
    HSM_CROP_PERCENT_ZOOM = (_e878 / 100.0);
    float _e881 = _group_0_binding_0_fs.HSM_CROP_PERCENT_TOP;
    HSM_CROP_PERCENT_TOP = (_e881 / 100.0);
    float _e884 = _group_0_binding_0_fs.HSM_CROP_PERCENT_BOTTOM;
    HSM_CROP_PERCENT_BOTTOM = (_e884 / 100.0);
    float _e887 = _group_0_binding_0_fs.HSM_CROP_PERCENT_LEFT;
    HSM_CROP_PERCENT_LEFT = (_e887 / 100.0);
    float _e890 = _group_0_binding_0_fs.HSM_CROP_PERCENT_RIGHT;
    HSM_CROP_PERCENT_RIGHT = (_e890 / 100.0);
    float _e893 = _group_0_binding_0_fs.HSM_CROP_BLACK_THRESHOLD;
    HSM_CROP_BLACK_THRESHOLD = (_e893 / 100.0);
    float _e896 = _group_0_binding_0_fs.HSM_CORE_RES_SAMPLING_MULT_SCANLINE_DIR;
    HSM_CORE_RES_SAMPLING_MULT_SCANLINE_DIR = (_e896 / 100.0);
    float _e899 = _group_0_binding_0_fs.HSM_DOWNSAMPLE_BLUR_SCANLINE_DIR;
    HSM_DOWNSAMPLE_BLUR_SCANLINE_DIR = (_e899 / 100.0);
    float _e902 = _group_0_binding_0_fs.HSM_CORE_RES_SAMPLING_MULT_OPPOSITE_DIR;
    HSM_CORE_RES_SAMPLING_MULT_OPPOSITE_DIR = (_e902 / 100.0);
    float _e905 = _group_0_binding_0_fs.HSM_DOWNSAMPLE_BLUR_OPPOSITE_DIR;
    HSM_DOWNSAMPLE_BLUR_OPPOSITE_DIR = (_e905 / 100.0);
    float _e908 = _group_0_binding_0_fs.HSM_SCANLINE_DIRECTION;
    HSM_SCANLINE_DIRECTION = _e908;
    HSM_USE_GEOM = 0.0;
    float _e910 = _group_0_binding_0_fs.HSM_CURVATURE_MODE;
    HSM_CURVATURE_MODE = _e910;
    float _e912 = _group_0_binding_0_fs.HSM_CURVATURE_3D_RADIUS;
    HSM_CURVATURE_3D_RADIUS = (_e912 / 100.0);
    float _e915 = _group_0_binding_0_fs.HSM_CURVATURE_3D_VIEW_DIST;
    HSM_CURVATURE_3D_VIEW_DIST = (_e915 / 100.0);
    float _e918 = _group_0_binding_0_fs.HSM_CURVATURE_3D_TILT_ANGLE_X;
    HSM_CURVATURE_3D_TILT_ANGLE_X = (_e918 / 100.0);
    float _e921 = _group_0_binding_0_fs.HSM_CURVATURE_3D_TILT_ANGLE_Y;
    HSM_CURVATURE_3D_TILT_ANGLE_Y = (_e921 / 100.0);
    float _e924 = _group_0_binding_0_fs.HSM_CRT_CURVATURE_SCALE;
    HSM_CRT_CURVATURE_SCALE = (_e924 / 100.0);
    float _e927 = _group_0_binding_0_fs.HSM_CACHE_GRAPHICS_ON;
    HSM_CACHE_GRAPHICS_ON = _e927;
    float _e929 = _group_0_binding_0_fs.HSM_CACHE_UPDATE_INDICATOR_MODE;
    HSM_CACHE_UPDATE_INDICATOR_MODE = _e929;
    float _e931 = _group_0_binding_0_fs.HSM_AB_COMPARE_SHOW_MODE;
    HSM_AB_COMPARE_SHOW_MODE = _e931;
    float _e933 = _group_0_binding_0_fs.HSM_AB_COMPARE_AREA;
    HSM_AB_COMPARE_AREA = _e933;
    float _e935 = _group_0_binding_0_fs.HSM_AB_COMPARE_SPLIT_POSITION;
    HSM_AB_COMPARE_SPLIT_POSITION = (_e935 / 100.0);
    float _e938 = _group_0_binding_0_fs.HSM_AB_COMPARE_FREEZE_CRT_TUBE;
    HSM_AB_COMPARE_FREEZE_CRT_TUBE = _e938;
    float _e940 = _group_0_binding_0_fs.HSM_AB_COMPARE_FREEZE_GRAPHICS;
    HSM_AB_COMPARE_FREEZE_GRAPHICS = _e940;
    float _e942 = _group_0_binding_0_fs.HSM_SHOW_PASS_INDEX;
    HSM_SHOW_PASS_INDEX = _e942;
    float _e944 = _group_0_binding_0_fs.HSM_SHOW_PASS_APPLY_SCREEN_COORD;
    HSM_SHOW_PASS_APPLY_SCREEN_COORD = _e944;
    float _e946 = _group_0_binding_0_fs.HSM_SHOW_PASS_ALPHA;
    HSM_SHOW_PASS_ALPHA = _e946;
    float _e948 = _group_0_binding_0_fs.HSM_SCREEN_VIGNETTE_DUALSCREEN_VIS_MODE;
    HSM_SCREEN_VIGNETTE_DUALSCREEN_VIS_MODE = _e948;
    float _e950 = _group_0_binding_0_fs.HSM_MONOCHROME_DUALSCREEN_VIS_MODE;
    HSM_MONOCHROME_DUALSCREEN_VIS_MODE = _e950;
    float _e952 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_MODE;
    HSM_TUBE_DIFFUSE_MODE = _e952;
    float _e954 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_AMOUNT;
    HSM_TUBE_DIFFUSE_IMAGE_AMOUNT = (_e954 / 100.0);
    float _e957 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_DUALSCREEN_VIS_MODE;
    HSM_TUBE_DIFFUSE_IMAGE_DUALSCREEN_VIS_MODE = _e957;
    float _e959 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_COLORIZE_ON;
    HSM_TUBE_DIFFUSE_IMAGE_COLORIZE_ON = _e959;
    float _e961 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_HUE;
    HSM_TUBE_DIFFUSE_IMAGE_HUE = (_e961 / 360.0);
    float _e964 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_SATURATION;
    HSM_TUBE_DIFFUSE_IMAGE_SATURATION = (_e964 / 100.0);
    float _e967 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_BRIGHTNESS;
    HSM_TUBE_DIFFUSE_IMAGE_BRIGHTNESS = (_e967 / 100.0);
    float _e970 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_GAMMA;
    HSM_TUBE_DIFFUSE_IMAGE_GAMMA = _e970;
    float _e972 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_AMBIENT_LIGHTING;
    HSM_TUBE_DIFFUSE_IMAGE_AMBIENT_LIGHTING = (_e972 / 100.0);
    float _e975 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_AMBIENT2_LIGHTING;
    HSM_TUBE_DIFFUSE_IMAGE_AMBIENT2_LIGHTING = (_e975 / 100.0);
    float _e978 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_SCALE;
    HSM_TUBE_DIFFUSE_IMAGE_SCALE = (_e978 / 100.0);
    float _e981 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_SCALE_X;
    HSM_TUBE_DIFFUSE_IMAGE_SCALE_X = (_e981 / 100.0);
    float _e984 = _group_0_binding_0_fs.HSM_TUBE_DIFFUSE_IMAGE_ROTATION;
    HSM_TUBE_DIFFUSE_IMAGE_ROTATION = _e984;
    float _e986 = _group_0_binding_0_fs.HSM_TUBE_SHADOW_IMAGE_ON;
    HSM_TUBE_SHADOW_IMAGE_ON = _e986;
    float _e988 = _group_0_binding_0_fs.HSM_TUBE_SHADOW_IMAGE_OPACITY;
    HSM_TUBE_SHADOW_IMAGE_OPACITY = (_e988 / 100.0);
    float _e991 = _group_0_binding_0_fs.HSM_TUBE_SHADOW_IMAGE_POS_X;
    HSM_TUBE_SHADOW_IMAGE_POS_X = (_e991 / 100.0);
    float _e994 = _group_0_binding_0_fs.HSM_TUBE_SHADOW_IMAGE_POS_Y;
    HSM_TUBE_SHADOW_IMAGE_POS_Y = (_e994 / 100.0);
    float _e997 = _group_0_binding_0_fs.HSM_TUBE_SHADOW_IMAGE_SCALE_X;
    HSM_TUBE_SHADOW_IMAGE_SCALE_X = (_e997 / 100.0);
    float _e1000 = _group_0_binding_0_fs.HSM_TUBE_SHADOW_IMAGE_SCALE_Y;
    HSM_TUBE_SHADOW_IMAGE_SCALE_Y = (_e1000 / 100.0);
    float _e1003 = _group_0_binding_0_fs.HSM_TUBE_SHADOW_CURVATURE_SCALE;
    HSM_TUBE_SHADOW_CURVATURE_SCALE = (_e1003 / 100.0);
    float _e1006 = _group_0_binding_0_fs.HSM_TUBE_STATIC_REFLECTION_IMAGE_ON;
    HSM_TUBE_STATIC_REFLECTION_IMAGE_ON = _e1006;
    float _e1008 = _group_0_binding_0_fs.HSM_TUBE_STATIC_REFLECTION_IMAGE_DUALSCREEN_VIS_MODE;
    HSM_TUBE_STATIC_REFLECTION_IMAGE_DUALSCREEN_VIS_MODE = _e1008;
    float _e1010 = _group_0_binding_0_fs.HSM_TUBE_STATIC_REFLECTION_IMAGE_OPACITY;
    HSM_TUBE_STATIC_REFLECTION_IMAGE_OPACITY = (_e1010 / 100.0);
    float _e1013 = _group_0_binding_0_fs.HSM_TUBE_STATIC_OPACITY_DIFFUSE_MULTIPLY;
    HSM_TUBE_STATIC_OPACITY_DIFFUSE_MULTIPLY = (_e1013 / 100.0);
    float _e1016 = _group_0_binding_0_fs.HSM_TUBE_STATIC_BLACK_LEVEL;
    HSM_TUBE_STATIC_BLACK_LEVEL = ((_e1016 / 1000.0) + 1.0);
    float _e1020 = _group_0_binding_0_fs.HSM_TUBE_STATIC_AMBIENT_LIGHTING;
    HSM_TUBE_STATIC_AMBIENT_LIGHTING = (_e1020 / 100.0);
    float _e1023 = _group_0_binding_0_fs.HSM_TUBE_STATIC_AMBIENT2_LIGHTING;
    HSM_TUBE_STATIC_AMBIENT2_LIGHTING = (_e1023 / 100.0);
    float _e1026 = _group_0_binding_0_fs.HSM_TUBE_STATIC_SCALE;
    HSM_TUBE_STATIC_SCALE = (_e1026 / 100.0);
    float _e1029 = _group_0_binding_0_fs.HSM_TUBE_STATIC_SCALE_X;
    HSM_TUBE_STATIC_SCALE_X = (_e1029 / 100.0);
    float _e1032 = _group_0_binding_0_fs.HSM_TUBE_STATIC_POS_X;
    HSM_TUBE_STATIC_POS_X = (_e1032 / -1000.0);
    float _e1035 = _group_0_binding_0_fs.HSM_TUBE_STATIC_POS_Y;
    HSM_TUBE_STATIC_POS_Y = (_e1035 / 1000.0);
    float _e1038 = _group_0_binding_0_fs.HSM_TUBE_STATIC_SHADOW_OPACITY;
    HSM_TUBE_STATIC_SHADOW_OPACITY = (_e1038 / 100.0);
    float _e1041 = _group_0_binding_0_fs.HSM_TUBE_STATIC_DITHER_SAMPLES;
    HSM_TUBE_STATIC_DITHER_SAMPLES = _e1041;
    float _e1043 = _group_0_binding_0_fs.HSM_TUBE_STATIC_DITHER_DISTANCE;
    HSM_TUBE_STATIC_DITHER_DISTANCE = _e1043;
    float _e1045 = _group_0_binding_0_fs.HSM_TUBE_STATIC_DITHER_AMOUNT;
    HSM_TUBE_STATIC_DITHER_AMOUNT = _e1045;
    float _e1047 = _group_0_binding_0_fs.HSM_TUBE_OPACITY;
    HSM_TUBE_OPACITY = (_e1047 / 100.0);
    float _e1050 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_ON;
    HSM_TUBE_COLORED_GEL_IMAGE_ON = _e1050;
    float _e1052 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_SCALE;
    HSM_TUBE_COLORED_GEL_IMAGE_SCALE = (_e1052 / 100.0);
    float _e1055 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_FLIP_HORIZONTAL;
    HSM_TUBE_COLORED_GEL_IMAGE_FLIP_HORIZONTAL = -(((_e1055 * 2.0) - 1.0));
    float _e1060 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_FLIP_VERTICAL;
    HSM_TUBE_COLORED_GEL_IMAGE_FLIP_VERTICAL = -(((_e1060 * 2.0) - 1.0));
    float _e1065 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_DUALSCREEN_VIS_MODE;
    HSM_TUBE_COLORED_GEL_IMAGE_DUALSCREEN_VIS_MODE = _e1065;
    float _e1067 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_MULTIPLY_AMOUNT;
    HSM_TUBE_COLORED_GEL_IMAGE_MULTIPLY_AMOUNT = (_e1067 / 100.0);
    float _e1070 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_ADDITIVE_AMOUNT;
    HSM_TUBE_COLORED_GEL_IMAGE_ADDITIVE_AMOUNT = (_e1070 / 100.0);
    float _e1073 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_NORMAL_AMOUNT;
    HSM_TUBE_COLORED_GEL_IMAGE_NORMAL_AMOUNT = (_e1073 / 100.0);
    float _e1076 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_TRANSPARENCY_THRESHOLD;
    HSM_TUBE_COLORED_GEL_IMAGE_TRANSPARENCY_THRESHOLD = (_e1076 / 100.0);
    float _e1079 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_NORMAL_BRIGHTNESS;
    HSM_TUBE_COLORED_GEL_IMAGE_NORMAL_BRIGHTNESS = (_e1079 / 100.0);
    float _e1082 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_NORMAL_VIGNETTE;
    HSM_TUBE_COLORED_GEL_IMAGE_NORMAL_VIGNETTE = (_e1082 / 100.0);
    float _e1085 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_FAKE_SCANLINE_AMOUNT;
    HSM_TUBE_COLORED_GEL_IMAGE_FAKE_SCANLINE_AMOUNT = (_e1085 / 100.0);
    float _e1088 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_AMBIENT_LIGHTING;
    HSM_TUBE_COLORED_GEL_IMAGE_AMBIENT_LIGHTING = (_e1088 / 100.0);
    float _e1091 = _group_0_binding_0_fs.HSM_TUBE_COLORED_GEL_IMAGE_AMBIENT2_LIGHTING;
    HSM_TUBE_COLORED_GEL_IMAGE_AMBIENT2_LIGHTING = (_e1091 / 100.0);
    HSM_SHOW_CRT_ON_TOP_OF_COLORED_GEL = 0.0;
    float _e1094 = _group_0_binding_0_fs.HSM_DUALSCREEN_MODE;
    HSM_DUALSCREEN_MODE = _e1094;
    float _e1096 = _group_0_binding_0_fs.HSM_DUALSCREEN_CORE_IMAGE_SPLIT_MODE;
    HSM_DUALSCREEN_CORE_IMAGE_SPLIT_MODE = _e1096;
    float _e1098 = _group_0_binding_0_fs.HSM_DUALSCREEN_CORE_IMAGE_SWAP_SCREENS;
    HSM_DUALSCREEN_CORE_IMAGE_SWAP_SCREENS = _e1098;
    float _e1100 = _group_0_binding_0_fs.HSM_DUALSCREEN_CORE_IMAGE_SPLIT_OFFSET;
    HSM_DUALSCREEN_CORE_IMAGE_SPLIT_OFFSET = (_e1100 / 1000.0);
    float _e1103 = _group_0_binding_0_fs.HSM_DUALSCREEN_VIEWPORT_SPLIT_LOCATION;
    HSM_DUALSCREEN_VIEWPORT_SPLIT_LOCATION = (_e1103 / 1000.0);
    float _e1106 = _group_0_binding_0_fs.HSM_DUALSCREEN_SHIFT_POSITION_WITH_SCALE;
    HSM_DUALSCREEN_SHIFT_POSITION_WITH_SCALE = _e1106;
    float _e1108 = _group_0_binding_0_fs.HSM_DUALSCREEN_POSITION_OFFSET_BETWEEN_SCREENS;
    HSM_DUALSCREEN_POSITION_OFFSET_BETWEEN_SCREENS = (_e1108 / 1000.0);
    float _e1111 = _group_0_binding_0_fs.HSM_2ND_SCREEN_ASPECT_RATIO_MODE;
    HSM_2ND_SCREEN_ASPECT_RATIO_MODE = _e1111;
    float _e1113 = _group_0_binding_0_fs.HSM_2ND_SCREEN_INDEPENDENT_SCALE;
    HSM_2ND_SCREEN_INDEPENDENT_SCALE = _e1113;
    float _e1115 = _group_0_binding_0_fs.HSM_2ND_SCREEN_SCALE_OFFSET;
    HSM_2ND_SCREEN_SCALE_OFFSET = (_e1115 / 100.0);
    float _e1118 = _group_0_binding_0_fs.HSM_2ND_SCREEN_POS_X;
    HSM_2ND_SCREEN_POS_X = (_e1118 / 1000.0);
    float _e1121 = _group_0_binding_0_fs.HSM_2ND_SCREEN_POS_Y;
    HSM_2ND_SCREEN_POS_Y = (_e1121 / 1000.0);
    float _e1124 = _group_0_binding_0_fs.HSM_2ND_SCREEN_CROP_PERCENT_ZOOM;
    HSM_2ND_SCREEN_CROP_PERCENT_ZOOM = (_e1124 / 100.0);
    float _e1127 = _group_0_binding_0_fs.HSM_2ND_SCREEN_CROP_PERCENT_TOP;
    HSM_2ND_SCREEN_CROP_PERCENT_TOP = (_e1127 / 100.0);
    float _e1130 = _group_0_binding_0_fs.HSM_2ND_SCREEN_CROP_PERCENT_BOTTOM;
    HSM_2ND_SCREEN_CROP_PERCENT_BOTTOM = (_e1130 / 100.0);
    float _e1133 = _group_0_binding_0_fs.HSM_2ND_SCREEN_CROP_PERCENT_LEFT;
    HSM_2ND_SCREEN_CROP_PERCENT_LEFT = (_e1133 / 100.0);
    float _e1136 = _group_0_binding_0_fs.HSM_2ND_SCREEN_CROP_PERCENT_RIGHT;
    HSM_2ND_SCREEN_CROP_PERCENT_RIGHT = (_e1136 / 100.0);
    float _e1139 = _group_0_binding_0_fs.HSM_SCREEN_REFLECTION_SCALE;
    HSM_SCREEN_REFLECTION_SCALE = (_e1139 / 100.0);
    float _e1142 = _group_0_binding_0_fs.HSM_SCREEN_REFLECTION_POS_X;
    HSM_SCREEN_REFLECTION_POS_X = (_e1142 / 600.0);
    float _e1145 = _group_0_binding_0_fs.HSM_SCREEN_REFLECTION_POS_Y;
    HSM_SCREEN_REFLECTION_POS_Y = (_e1145 / 600.0);
    float _e1148 = _group_0_binding_0_fs.HSM_AMBIENT1_HUE;
    HSM_AMBIENT1_HUE = (_e1148 / 360.0);
    float _e1151 = _group_0_binding_0_fs.HSM_AMBIENT1_SATURATION;
    HSM_AMBIENT1_SATURATION = (_e1151 / 100.0);
    float _e1154 = _group_0_binding_0_fs.HSM_AMBIENT1_VALUE;
    HSM_AMBIENT1_VALUE = (_e1154 / 100.0);
    float _e1157 = _group_0_binding_0_fs.HSM_AMBIENT1_CONTRAST;
    HSM_AMBIENT1_CONTRAST = (_e1157 / 100.0);
    float _e1160 = _group_0_binding_0_fs.HSM_AMBIENT1_SCALE_KEEP_ASPECT;
    HSM_AMBIENT1_SCALE_KEEP_ASPECT = _e1160;
    float _e1162 = _group_0_binding_0_fs.HSM_AMBIENT1_SCALE_INHERIT_MODE;
    HSM_AMBIENT1_SCALE_INHERIT_MODE = _e1162;
    float _e1164 = _group_0_binding_0_fs.HSM_AMBIENT1_SCALE;
    HSM_AMBIENT1_SCALE = (_e1164 / 100.0);
    float _e1167 = _group_0_binding_0_fs.HSM_AMBIENT1_SCALE_X;
    HSM_AMBIENT1_SCALE_X = (_e1167 / 100.0);
    float _e1170 = _group_0_binding_0_fs.HSM_AMBIENT1_ROTATE;
    HSM_AMBIENT1_ROTATE = _e1170;
    float _e1172 = _group_0_binding_0_fs.HSM_AMBIENT1_MIRROR_HORZ;
    HSM_AMBIENT1_MIRROR_HORZ = _e1172;
    float _e1174 = _group_0_binding_0_fs.HSM_AMBIENT1_POS_INHERIT_MODE;
    HSM_AMBIENT1_POS_INHERIT_MODE = _e1174;
    float _e1176 = _group_0_binding_0_fs.HSM_AMBIENT1_POSITION_X;
    HSM_AMBIENT1_POSITION_X = (_e1176 / -1000.0);
    float _e1179 = _group_0_binding_0_fs.HSM_AMBIENT1_POSITION_Y;
    HSM_AMBIENT1_POSITION_Y = ((-1.0 * _e1179) / -1000.0);
    HSM_AMBIENT1_DITHERING_SAMPLES = 0.0;
    float _e1183 = _group_0_binding_0_fs.HSM_AMBIENT2_HUE;
    HSM_AMBIENT2_HUE = (_e1183 / 360.0);
    float _e1186 = _group_0_binding_0_fs.HSM_AMBIENT2_SATURATION;
    HSM_AMBIENT2_SATURATION = (_e1186 / 100.0);
    float _e1189 = _group_0_binding_0_fs.HSM_AMBIENT2_VALUE;
    HSM_AMBIENT2_VALUE = (_e1189 / 100.0);
    float _e1192 = _group_0_binding_0_fs.HSM_AMBIENT2_CONTRAST;
    HSM_AMBIENT2_CONTRAST = (_e1192 / 100.0);
    float _e1195 = _group_0_binding_0_fs.HSM_AMBIENT2_SCALE_KEEP_ASPECT;
    HSM_AMBIENT2_SCALE_KEEP_ASPECT = _e1195;
    float _e1197 = _group_0_binding_0_fs.HSM_AMBIENT2_SCALE_INHERIT_MODE;
    HSM_AMBIENT2_SCALE_INHERIT_MODE = _e1197;
    float _e1199 = _group_0_binding_0_fs.HSM_AMBIENT2_SCALE;
    HSM_AMBIENT2_SCALE = (_e1199 / 100.0);
    float _e1202 = _group_0_binding_0_fs.HSM_AMBIENT2_SCALE_X;
    HSM_AMBIENT2_SCALE_X = (_e1202 / 100.0);
    float _e1205 = _group_0_binding_0_fs.HSM_AMBIENT2_ROTATE;
    HSM_AMBIENT2_ROTATE = _e1205;
    float _e1207 = _group_0_binding_0_fs.HSM_AMBIENT2_MIRROR_HORZ;
    HSM_AMBIENT2_MIRROR_HORZ = _e1207;
    float _e1209 = _group_0_binding_0_fs.HSM_AMBIENT2_POS_INHERIT_MODE;
    HSM_AMBIENT2_POS_INHERIT_MODE = _e1209;
    float _e1211 = _group_0_binding_0_fs.HSM_AMBIENT2_POSITION_X;
    HSM_AMBIENT2_POSITION_X = (_e1211 / -1000.0);
    float _e1214 = _group_0_binding_0_fs.HSM_AMBIENT2_POSITION_Y;
    HSM_AMBIENT2_POSITION_Y = ((-1.0 * _e1214) / -1000.0);
    float _e1218 = _group_0_binding_0_fs.HSM_BZL_OPACITY;
    HSM_BZL_OPACITY = (_e1218 / 100.0);
    float _e1221 = _group_0_binding_0_fs.HSM_BZL_BLEND_MODE;
    HSM_BZL_BLEND_MODE = _e1221;
    float _e1223 = _group_0_binding_0_fs.HSM_BZL_WIDTH;
    HSM_BZL_WIDTH = (_e1223 * 0.0008624);
    float _e1226 = _group_0_binding_0_fs.HSM_BZL_HEIGHT;
    HSM_BZL_HEIGHT = (_e1226 * 0.0008732);
    float _e1229 = _group_0_binding_0_fs.HSM_BZL_INNER_CORNER_RADIUS_SCALE;
    HSM_BZL_INNER_CORNER_RADIUS_SCALE = (_e1229 / 100.0);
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
    vec2 _e1231 = vTexCoord_2;
    param_112 = _e1231;
    vec2 _e1232 = HSM_GetViewportCoordWithZoomAndPan_u0028_vf2_u003b(param_112);
    viewportCoordTransformed = _e1232;
    vec2 _e1233 = vTexCoord_2;
    param_113 = _e1233;
    vec4 _e1234 = HSM_UpdateGlobalScreenValuesFromCache_u0028_s21_u003b_vf2_u003b(_group_0_binding_8_fs, param_113);
    vec2 _e1235 = CROPPED_ROTATED_SIZE_WITH_RES_MULT;
    SourceSize = _e1235;
    float _e1236 = USE_VERTICAL_SCANLINES;
    TATE = _e1236;
    vec2 _e1237 = SCREEN_COORD;
    cache_bounds_coord = _e1237;
    vec2 _e1238 = cache_bounds_coord;
    param_114 = _e1238;
    bool _e1239 = HHLP_IsOutsideCoordSpace_u0028_vf2_u003b(param_114);
    if (_e1239) {
        FragColor = vec4(0.0, 0.0, 0.0, 0.0);
        return;
    }
    float _e1240 = HSM_GetNoScanlineMode_u0028_();
    no_scanlines = _e1240;
    vec4 _e1241 = texture(_group_0_binding_2_fs, vec2(vec2(0.25, 0.25)));
    gamma_in = (1.0 / _e1241.w);
    vec4 _e1244 = texture(_group_0_binding_2_fs, vec2(vec2(0.75, 0.25)));
    intera = _e1244.w;
    float _e1246 = intera;
    float _e1248 = no_scanlines;
    bool _e1250 = ((_e1246 < 0.35) || (_e1248 > 0.025));
    phi_3624_ = _e1250;
    if (_e1250) {
        float _e1252 = _group_0_binding_0_fs.hiscan;
        phi_3624_ = (_e1252 < 0.5);
    }
    bool _e1255 = phi_3624_;
    interb = _e1255;
    float _e1256 = TATE;
    notate = (_e1256 < 0.5);
    vec2 _e1258 = vTexCoord_2;
    pos1_ = _e1258;
    vec4 _e1259 = texture(_group_0_binding_3_fs, vec2(vec2(0.5, 0.5)));
    raster_bloom_avg_lum_1 = _e1259.w;
    screen_curved_coord_1 = vec2(0.5, 0.5);
    vec2 _e1261 = SCREEN_COORD;
    param_115 = _e1261;
    vec2 _e1262 = SCREEN_SCALE;
    param_116 = _e1262;
    float _e1263 = raster_bloom_avg_lum_1;
    param_117 = _e1263;
    vec2 _e1264 = screen_curved_coord_1;
    param_118 = _e1264;
    vec2 _e1265 = HSM_GetCrtShaderFinalCoord_u0028_vf2_u003b_vf2_u003b_f1_u003b_vf2_u003b(param_115, param_116, param_117, param_118);
    vec2 _e1266 = param_118;
    screen_curved_coord_1 = _e1266;
    screen_curved_coord_with_overscan_and_mirror_1 = _e1265;
    vec2 _e1267 = screen_curved_coord_with_overscan_and_mirror_1;
    pos_3 = _e1267;
    vec2 _e1268 = pos1_;
    vec4 _e1269 = texture(_group_0_binding_7_fs, vec2(_e1268));
    color = _e1269.xyz;
    vec2 _e1271 = pos_3;
    param_119 = _e1271;
    vec4 _e1272 = HSM_GetCroppedTexSample_u0028_s21_u003b_vf2_u003b(_group_0_binding_5_fs, param_119);
    Bloom = _e1272.xyz;
    vec2 _e1274 = pos_3;
    param_120 = _e1274;
    vec4 _e1275 = HSM_GetCroppedTexSample_u0028_s21_u003b_vf2_u003b(_group_0_binding_4_fs, param_120);
    Glow = _e1275.xyz;
    vec2 _e1277 = screen_curved_coord_1;
    float _e1284 = _group_0_binding_0_fs.HSM_GLOBAL_CORNER_RADIUS;
    float _e1286 = _group_0_binding_0_fs.HSM_SCREEN_CORNER_RADIUS_SCALE;
    param_121 = (((_e1277 - vec2(0.5)) * 0.999) + vec2(0.5));
    float _e1289 = SCREEN_ASPECT;
    param_122 = _e1289;
    param_123 = (_e1284 * (_e1286 / 100.0));
    param_124 = 0.9;
    float _e1290 = HSM_GetCornerMask_u0028_vf2_u003b_f1_u003b_f1_u003b_f1_u003b(param_121, param_122, param_123, param_124);
    screen_mask = _e1290;
    float _e1291 = screen_mask;
    is_inside_screen = (_e1291 > 0.001);
    bool _e1293 = is_inside_screen;
    phi_3698_ = _e1293;
    if (_e1293) {
        float _e1295 = _group_0_binding_0_fs.GDV_DECONVERGENCE_ON;
        phi_3698_ = (_e1295 > 0.5);
    }
    bool _e1298 = phi_3698_;
    phi_3725_ = _e1298;
    if (_e1298) {
        float _e1300 = _group_0_binding_0_fs.deconrr;
        float _e1303 = _group_0_binding_0_fs.deconrry;
        float _e1307 = _group_0_binding_0_fs.deconrg;
        float _e1311 = _group_0_binding_0_fs.deconrgy;
        float _e1315 = _group_0_binding_0_fs.deconrb;
        float _e1319 = _group_0_binding_0_fs.deconrby;
        phi_3725_ = ((((((abs(_e1300) + abs(_e1303)) + abs(_e1307)) + abs(_e1311)) + abs(_e1315)) + abs(_e1319)) > 0.2);
    }
    bool _e1324 = phi_3725_;
    if (_e1324) {
        vec3 _e1325 = color;
        param_125 = _e1325;
        vec3 _e1326 = Bloom;
        param_126 = _e1326;
        vec3 _e1327 = Glow;
        param_127 = _e1327;
        vec2 _e1328 = pos1_;
        param_128 = _e1328;
        vec2 _e1329 = pos_3;
        param_129 = _e1329;
        fetch_pixel_u0028_vf3_u003b_vf3_u003b_vf3_u003b_vf2_u003b_vf2_u003b(param_125, param_126, param_127, param_128, param_129);
        vec3 _e1330 = param_125;
        color = _e1330;
        vec3 _e1331 = param_126;
        Bloom = _e1331;
        vec3 _e1332 = param_127;
        Glow = _e1332;
    }
    float _e1334 = color[0u];
    float _e1336 = color[1u];
    float _e1339 = color[2u];
    param_130 = max(max(_e1334, _e1336), _e1339);
    float _e1341 = igc_u0028_f1_u003b(param_130);
    cm = _e1341;
    vec2 _e1342 = pos1_;
    vec4 _e1343 = texture(_group_0_binding_7_fs, vec2(_e1342));
    mx1_ = _e1343.w;
    float _e1345 = mx1_;
    float _e1346 = cm;
    colmx = max(_e1345, _e1346);
    float _e1348 = cm;
    float _e1350 = colmx;
    w3_ = min(((_e1348 + 0.0001) / (_e1350 + 0.0005)), 1.0);
    bool _e1354 = interb;
    if (_e1354) {
        w3_ = 1.0;
    }
    float _e1355 = TATE;
    dx_1 = mix(vec2(0.001, 0.0), vec2(0.0, 0.001), vec2(_e1355));
    vec2 _e1358 = pos1_;
    vec2 _e1359 = dx_1;
    vec4 _e1361 = texture(_group_0_binding_7_fs, vec2((_e1358 - _e1359)));
    mx0_ = _e1361.w;
    vec2 _e1363 = pos1_;
    vec2 _e1364 = dx_1;
    vec4 _e1366 = texture(_group_0_binding_7_fs, vec2((_e1363 + _e1364)));
    mx2_ = _e1366.w;
    float _e1368 = mx0_;
    float _e1369 = mx1_;
    float _e1371 = mx2_;
    float _e1372 = cm;
    mxg = max(max(_e1368, _e1369), max(_e1371, _e1372));
    float _e1375 = mxg;
    float _e1376 = gamma_in;
    mx_1 = pow(_e1375, (1.4 / _e1376));
    float _e1380 = CROPPED_ROTATED_SIZE_WITH_RES_MULT[0u];
    float _e1384 = CROPPED_ROTATED_SIZE_WITH_RES_MULT[1u];
    float _e1387 = TATE;
    dx_1 = (mix(vec2((1.0 / _e1380), 0.0), vec2(0.0, (1.0 / _e1384)), vec2(_e1387)) * 0.25);
    float _e1392 = SCREEN_SCALE[1u];
    vec2 _e1394 = dx_1;
    dx_1 = (_e1394 * (_e1392 / 0.8297));
    vec2 _e1396 = pos1_;
    vec2 _e1397 = dx_1;
    vec4 _e1399 = texture(_group_0_binding_7_fs, vec2((_e1396 - _e1397)));
    mx0_ = _e1399.w;
    vec2 _e1401 = pos1_;
    vec2 _e1402 = dx_1;
    vec4 _e1404 = texture(_group_0_binding_7_fs, vec2((_e1401 + _e1402)));
    mx2_ = _e1404.w;
    float _e1406 = mx0_;
    float _e1407 = mx2_;
    float _e1410 = mx1_;
    mb_1 = (1.0 - min((abs((_e1406 - _e1407)) / (0.5 + _e1410)), 1.0));
    one_1 = vec3(1.0, 1.0, 1.0);
    vec3 _e1415 = color;
    orig1_ = _e1415;
    vec3 _e1416 = one_1;
    cmask = _e1416;
    vec3 _e1417 = one_1;
    cmask1_ = _e1417;
    vec3 _e1418 = one_1;
    cmask2_ = _e1418;
    mwidths = float[14](2.0, 3.0, 3.0, 3.0, 6.0, 2.4, 3.5, 2.4, 3.25, 3.5, 4.5, 4.25, 7.5, 6.25);
    float _e1420 = _group_0_binding_0_fs.shadowMask;
    float _e1423 = mwidths[int(_e1420)];
    mwidth = _e1423;
    float _e1424 = mwidth;
    mask_compensate = fract(_e1424);
    float _e1427 = _group_0_binding_0_fs.shadowMask;
    if ((_e1427 > -0.5)) {
        vec2 _e1429 = vTexCoord_2;
        vec4 _e1431 = _group_0_binding_0_fs.OutputSize;
        maskcoord = ((_e1429 * _e1431.xy).yx * 1.00001);
        bool _e1436 = notate;
        if (_e1436) {
            vec2 _e1437 = maskcoord;
            maskcoord = _e1437.yx;
        }
        vec2 _e1439 = maskcoord;
        scoord = _e1439;
        float _e1440 = mwidth;
        float _e1443 = _group_0_binding_0_fs.masksize;
        mwidth = (floor(_e1440) * max(_e1443, 1.0));
        float _e1446 = mwidth;
        swidth_1 = _e1446;
        float _e1448 = _group_0_binding_0_fs.mask_zoom;
        zoomed = (abs(_e1448) > 0.75);
        mscale = 1.0;
        vec2 _e1451 = maskcoord;
        maskcoord0_ = _e1451;
        float _e1453 = maskcoord[1u];
        float _e1455 = _group_0_binding_0_fs.masksize;
        maskcoord[1u] = floor((_e1453 / max(_e1455, 1.0)));
        float _e1460 = mwidth;
        float _e1462 = _group_0_binding_0_fs.mask_zoom;
        mwidth1_ = max((_e1460 + _e1462), 2.0);
        float _e1466 = _group_0_binding_0_fs.mshift;
        if ((_e1466 > 0.25)) {
            stagg_lvl = 1.0;
            float _e1469 = _group_0_binding_0_fs.mshift;
            if ((fract(_e1469) > 0.25)) {
                stagg_lvl = 2.0;
            }
            float _e1473 = maskcoord[1u];
            float _e1474 = stagg_lvl;
            float _e1475 = (2.0 * _e1474);
            float _e1481 = stagg_lvl;
            next_line = ((floor((_e1473 - (floor((_e1473 / _e1475)) * _e1475))) < _e1481) ? 1.0 : 0.0);
            float _e1485 = maskcoord0_[0u];
            float _e1486 = next_line;
            float _e1488 = mwidth1_;
            maskcoord0_[0u] = (_e1485 + ((_e1486 * 0.5) * _e1488));
        }
        vec2 _e1492 = maskcoord0_;
        float _e1494 = _group_0_binding_0_fs.masksize;
        maskcoord = (_e1492 / vec2(max(_e1494, 1.0)));
        bool _e1498 = zoomed;
        if (!(_e1498)) {
            vec2 _e1500 = maskcoord;
            param_131 = floor(_e1500);
            float _e1502 = mx_1;
            param_132 = _e1502;
            float _e1503 = mb_1;
            param_133 = _e1503;
            vec3 _e1504 = Mask_u0028_vf2_u003b_f1_u003b_f1_u003b(param_131, param_132, param_133);
            vec3 _e1505 = cmask;
            cmask = (_e1505 * _e1504);
        } else {
            float _e1507 = mwidth1_;
            float _e1508 = mwidth;
            mscale = (_e1507 / _e1508);
            float _e1511 = maskcoord[0u];
            float _e1512 = mscale;
            mlerp = fract((_e1511 / _e1512));
            float _e1516 = _group_0_binding_0_fs.mzoom_sh;
            if ((_e1516 > 0.025)) {
                float _e1519 = _group_0_binding_0_fs.mzoom_sh;
                float _e1521 = mlerp;
                float _e1524 = _group_0_binding_0_fs.mzoom_sh;
                mlerp = (((1.0 + _e1519) * _e1521) - (0.5 * _e1524));
            }
            float _e1528 = maskcoord[0u];
            float _e1529 = mscale;
            mcoord = floor((_e1528 / _e1529));
            float _e1533 = _group_0_binding_0_fs.shadowMask;
            bool _e1534 = (_e1533 == 12.0);
            phi_4018_ = _e1534;
            if (_e1534) {
                float _e1536 = _group_0_binding_0_fs.mask_zoom;
                phi_4018_ = (_e1536 == -2.0);
            }
            bool _e1539 = phi_4018_;
            if (_e1539) {
                float _e1541 = maskcoord[0u];
                float _e1542 = mscale;
                mcoord = ceil((_e1541 / _e1542));
            }
            float _e1545 = mcoord;
            float _e1547 = maskcoord[1u];
            param_134 = vec2(_e1545, _e1547);
            float _e1549 = mx_1;
            param_135 = _e1549;
            float _e1550 = mb_1;
            param_136 = _e1550;
            vec3 _e1551 = Mask_u0028_vf2_u003b_f1_u003b_f1_u003b(param_134, param_135, param_136);
            float _e1552 = mcoord;
            float _e1555 = maskcoord[1u];
            param_137 = vec2((_e1552 + 1.0), _e1555);
            float _e1557 = mx_1;
            param_138 = _e1557;
            float _e1558 = mb_1;
            param_139 = _e1558;
            vec3 _e1559 = Mask_u0028_vf2_u003b_f1_u003b_f1_u003b(param_137, param_138, param_139);
            float _e1560 = mlerp;
            vec3 _e1565 = cmask;
            cmask = (_e1565 * max(mix(_e1551, _e1559, vec3(_e1560)), vec3(0.0)));
        }
        float _e1568 = _group_0_binding_0_fs.slotwidth;
        if ((_e1568 > 0.5)) {
            float _e1571 = _group_0_binding_0_fs.slotwidth;
            swidth_1 = _e1571;
        }
        smask = 1.0;
        sm_offset = 0.0;
        float _e1573 = _group_0_binding_0_fs.shadowMask;
        bool _e1574 = (_e1573 == 0.0);
        phi_4074_ = _e1574;
        if (!(_e1574)) {
            float _e1577 = _group_0_binding_0_fs.shadowMask;
            phi_4074_ = (_e1577 == 2.0);
        }
        bool _e1580 = phi_4074_;
        phi_4081_ = _e1580;
        if (!(_e1580)) {
            float _e1583 = _group_0_binding_0_fs.shadowMask;
            phi_4081_ = (_e1583 == 5.0);
        }
        bool _e1586 = phi_4081_;
        phi_4088_ = _e1586;
        if (!(_e1586)) {
            float _e1589 = _group_0_binding_0_fs.shadowMask;
            phi_4088_ = (_e1589 == 6.0);
        }
        bool _e1592 = phi_4088_;
        phi_4095_ = _e1592;
        if (!(_e1592)) {
            float _e1595 = _group_0_binding_0_fs.shadowMask;
            phi_4095_ = (_e1595 == 8.0);
        }
        bool _e1598 = phi_4095_;
        phi_4102_ = _e1598;
        if (!(_e1598)) {
            float _e1601 = _group_0_binding_0_fs.shadowMask;
            phi_4102_ = (_e1601 == 11.0);
        }
        bool _e1604 = phi_4102_;
        bsm_offset = _e1604;
        bool _e1605 = zoomed;
        if (_e1605) {
            float _e1607 = _group_0_binding_0_fs.mask_layout;
            bool _e1609 = bsm_offset;
            if (((_e1607 < 0.5) && _e1609)) {
                sm_offset = 1.0;
            } else {
                bool _e1611 = bsm_offset;
                if (_e1611) {
                    sm_offset = -1.0;
                }
            }
        }
        float _e1612 = swidth_1;
        float _e1613 = mscale;
        swidth_1 = roundEven((_e1612 * _e1613));
        vec2 _e1616 = scoord;
        float _e1617 = sm_offset;
        param_140 = (_e1616 + vec2(_e1617, 0.0));
        float _e1620 = mx_1;
        param_141 = _e1620;
        float _e1621 = swidth_1;
        param_142 = _e1621;
        float _e1622 = SlotMask_u0028_vf2_u003b_f1_u003b_f1_u003b(param_140, param_141, param_142);
        smask = _e1622;
        float _e1623 = smask;
        float _e1625 = _group_0_binding_0_fs.smask_mit;
        float _e1626 = w3_;
        float _e1627 = w3_;
        float _e1629 = orig1_[0u];
        float _e1631 = orig1_[1u];
        float _e1634 = orig1_[2u];
        smask = clamp((_e1623 + mix(_e1625, 0.0, min(_e1626, pow((_e1627 * max(max(_e1629, _e1631), _e1634)), 0.33333)))), 0.0, 1.0);
        vec3 _e1642 = cmask;
        cmask2_ = _e1642;
        float _e1643 = smask;
        vec3 _e1644 = cmask;
        cmask = (_e1644 * _e1643);
        vec3 _e1646 = cmask;
        cmask1_ = _e1646;
        float _e1648 = _group_0_binding_0_fs.mask_bloom;
        if ((abs(_e1648) > 0.025)) {
            float _e1652 = Bloom[0u];
            float _e1654 = Bloom[1u];
            float _e1657 = Bloom[2u];
            float _e1659 = mxg;
            maxbl = max(max(max(_e1652, _e1654), _e1657), _e1659);
            float _e1661 = maxbl;
            float _e1662 = colmx;
            float _e1665 = _group_0_binding_0_fs.bloom_dist;
            maxbl = (_e1661 * max(mix(1.0, (2.0 - _e1662), _e1665), 0.0));
            float _e1670 = _group_0_binding_0_fs.mask_bloom;
            if ((_e1670 > 0.025)) {
                vec3 _e1672 = cmask;
                float _e1673 = maxbl;
                float _e1675 = _group_0_binding_0_fs.mask_bloom;
                vec3 _e1681 = cmask;
                cmask = max(min((_e1672 + vec3((_e1673 * _e1675))), vec3(1.0)), _e1681);
            } else {
                vec3 _e1683 = cmask;
                vec3 _e1684 = cmask;
                float _e1685 = maxbl;
                vec3 _e1689 = Bloom;
                param_143 = pow(_e1689, vec3(0.35, 0.35, 0.35));
                float _e1691 = maxbl;
                param_144 = _e1691;
                vec3 _e1692 = plant_u0028_vf3_u003b_f1_u003b(param_143, param_144);
                float _e1695 = _group_0_binding_0_fs.mask_bloom;
                vec3 _e1699 = cmask;
                cmask = max(mix(_e1683, ((_e1684 * (1.0 - (0.5 * _e1685))) + _e1692), vec3(-(_e1695))), _e1699);
            }
        }
        vec3 _e1701 = color;
        float _e1703 = _group_0_binding_0_fs.mask_gamma;
        float _e1704 = gamma_in;
        color = pow(_e1701, vec3((_e1703 / _e1704)));
        vec3 _e1708 = color;
        vec3 _e1709 = cmask;
        color = (_e1708 * _e1709);
        vec3 _e1711 = color;
        color = min(_e1711, vec3(1.0));
        vec3 _e1714 = color;
        float _e1715 = gamma_in;
        float _e1717 = _group_0_binding_0_fs.mask_gamma;
        color = pow(_e1714, vec3((_e1715 / _e1717)));
        vec3 _e1721 = cmask;
        cmask = min(_e1721, vec3(1.0));
        vec3 _e1724 = cmask1_;
        cmask1_ = min(_e1724, vec3(1.0));
    }
    float _e1728 = _group_0_binding_0_fs.mcut;
    float _e1730 = _group_0_binding_0_fs.maskstr;
    float _e1731 = mx_1;
    float _e1735 = mask_compensate;
    float _e1739 = mx_1;
    dark_compensate = mix((max(((clamp(mix(_e1728, _e1730, _e1731), 0.0, 1.0) - 1.0) + _e1735), 0.0) + 1.0), 1.0, _e1739);
    float _e1742 = _group_0_binding_0_fs.shadowMask;
    if ((_e1742 < -0.5)) {
        dark_compensate = 1.0;
    }
    float _e1745 = _group_0_binding_0_fs.brightboost;
    float _e1747 = _group_0_binding_0_fs.brightboost1_;
    float _e1748 = mx_1;
    bb = mix(_e1745, _e1747, _e1748);
    float _e1750 = bb;
    vec3 _e1751 = color;
    color = (_e1751 * _e1750);
    vec2 _e1753 = pos_3;
    param_145 = _e1753;
    vec4 _e1754 = HSM_GetCroppedTexSample_u0028_s21_u003b_vf2_u003b(_group_0_binding_2_fs, param_145);
    Ref = _e1754.xyz;
    vec2 _e1756 = pos_3;
    param_146 = _e1756;
    vec4 _e1757 = HSM_GetCroppedTexSample_u0028_s21_u003b_vf2_u003b(_group_0_binding_5_fs, param_146);
    maxb = _e1757.w;
    vec3 _e1759 = Bloom;
    Bloom1_ = _e1759;
    vec3 _e1760 = one_1;
    vec3 _e1761 = cmask;
    float _e1763 = _group_0_binding_0_fs.bmask1_;
    bcmask = mix(_e1760, _e1761, vec3(_e1763));
    vec3 _e1766 = one_1;
    vec3 _e1767 = cmask;
    float _e1769 = _group_0_binding_0_fs.hmask1_;
    hcmask = mix(_e1766, _e1767, vec3(_e1769));
    float _e1773 = _group_0_binding_0_fs.bloom;
    if ((abs(_e1773) > 0.025)) {
        float _e1777 = _group_0_binding_0_fs.bloom;
        if ((_e1777 < -0.01)) {
            vec3 _e1779 = Bloom;
            param_147 = _e1779;
            float _e1780 = maxb;
            param_148 = _e1780;
            vec3 _e1781 = plant_u0028_vf3_u003b_f1_u003b(param_147, param_148);
            Bloom1_ = _e1781;
        }
        vec3 _e1782 = Bloom1_;
        vec3 _e1783 = orig1_;
        vec3 _e1784 = color;
        float _e1787 = colmx;
        vec3 _e1788 = orig1_;
        vec3 _e1791 = color;
        vec3 _e1794 = Bloom1_;
        Bloom1_ = min((_e1782 * (_e1783 + _e1784)), max((((vec3(_e1787) + _e1788) - _e1791) * 0.5), (_e1794 * 0.001)));
        vec3 _e1798 = Bloom1_;
        vec3 _e1799 = Bloom1_;
        float _e1800 = colmx;
        vec3 _e1801 = orig1_;
        vec3 _e1803 = Bloom1_;
        vec3 _e1806 = color;
        Bloom1_ = ((_e1798 + mix(_e1799, mix((_e1801 * _e1800), _e1803, vec3(0.5)), (vec3(1.0) - _e1806))) * 0.5);
        vec3 _e1812 = bcmask;
        vec3 _e1813 = Bloom1_;
        float _e1815 = colmx;
        float _e1818 = _group_0_binding_0_fs.bloom_dist;
        Bloom1_ = ((_e1812 * _e1813) * max(mix(1.0, (2.0 - _e1815), _e1818), 0.0));
        vec3 _e1822 = color;
        float _e1824 = _group_0_binding_0_fs.mask_gamma;
        float _e1825 = gamma_in;
        float _e1830 = _group_0_binding_0_fs.bloom;
        vec3 _e1832 = Bloom1_;
        float _e1834 = _group_0_binding_0_fs.mask_gamma;
        float _e1835 = gamma_in;
        float _e1841 = gamma_in;
        float _e1843 = _group_0_binding_0_fs.mask_gamma;
        color = pow((pow(_e1822, vec3((_e1824 / _e1825))) + (pow(_e1832, vec3((_e1834 / _e1835))) * abs(_e1830))), vec3((_e1841 / _e1843)));
    }
    bool _e1847 = interb;
    if (!(_e1847)) {
        vec3 _e1849 = color;
        float _e1852 = w3_;
        param_149 = min(_e1849, vec3(1.0));
        param_150 = mix(1.0, _e1852, 0.6);
        vec3 _e1854 = declip_u0028_vf3_u003b_f1_u003b(param_149, param_150);
        color = _e1854;
    }
    float _e1856 = _group_0_binding_0_fs.halation;
    if ((_e1856 > 0.01)) {
        vec3 _e1858 = Bloom;
        vec3 _e1859 = Bloom;
        vec3 _e1860 = Bloom;
        vec3 _e1864 = Bloom;
        vec3 _e1866 = Bloom;
        float _e1868 = colmx;
        Bloom = mix(((_e1858 + (_e1859 * _e1860)) * 0.5), ((_e1864 * 0.75) * _e1866), vec3(_e1868));
        vec3 _e1871 = color;
        float _e1872 = maxb;
        float _e1873 = maxb;
        float _e1875 = maxb;
        float _e1876 = colmx;
        float _e1880 = Ref[0u];
        float _e1882 = Ref[1u];
        float _e1885 = Ref[2u];
        float _e1891 = w3_;
        float _e1892 = colmx;
        vec3 _e1896 = hcmask;
        vec3 _e1898 = Bloom;
        float _e1901 = _group_0_binding_0_fs.halation;
        color = (_e1871 + (((_e1896 * ((2.0 * max(((2.0 * mix((_e1872 * _e1873), _e1875, _e1876)) - (0.5 * max(max(_e1880, _e1882), _e1885))), 0.25)) * mix(1.0, _e1891, (0.5 * _e1892)))) * _e1898) * _e1901));
    } else {
        float _e1905 = _group_0_binding_0_fs.halation;
        if ((_e1905 < -0.01)) {
            float _e1908 = Bloom[0u];
            float _e1910 = Bloom[1u];
            float _e1913 = Bloom[2u];
            mbl = max(max(_e1908, _e1910), _e1913);
            vec3 _e1915 = Bloom;
            vec3 _e1916 = Ref;
            vec3 _e1918 = orig1_;
            vec3 _e1920 = Bloom;
            vec3 _e1921 = Bloom;
            vec3 _e1923 = Bloom;
            float _e1926 = mbl;
            float _e1927 = mbl;
            param_151 = (((_e1915 + _e1916) + _e1918) + ((_e1920 * _e1921) * _e1923));
            param_152 = min((_e1926 * _e1927), 0.75);
            vec3 _e1930 = plant_u0028_vf3_u003b_f1_u003b(param_151, param_152);
            Bloom = _e1930;
            vec3 _e1931 = color;
            float _e1932 = w3_;
            float _e1933 = colmx;
            vec3 _e1937 = hcmask;
            vec3 _e1939 = Bloom;
            float _e1942 = _group_0_binding_0_fs.halation;
            color = (_e1931 + (((_e1937 * (2.0 * mix(1.0, _e1932, (0.5 * _e1933)))) * _e1939) * -(_e1942)));
        }
    }
    float _e1946 = w3_;
    float _e1947 = colmx;
    w = (0.25 + (0.6 * mix(_e1946, 1.0, sqrt(_e1947))));
    float _e1953 = _group_0_binding_0_fs.smoothmask;
    if ((_e1953 > 0.5)) {
        vec3 _e1955 = color;
        color = min(_e1955, vec3(1.0));
        vec3 _e1958 = color;
        float _e1959 = w3_;
        float _e1964 = w3_;
        vec3 _e1966 = orig1_;
        float _e1967 = bb;
        vec3 _e1969 = color;
        float _e1970 = w3_;
        color = max((min((_e1958 / vec3(_e1959)), vec3(1.0)) * _e1964), min((_e1966 * _e1967), (_e1969 * (1.0 - _e1970))));
    }
    float _e1976 = _group_0_binding_0_fs.m_glow;
    if ((_e1976 < 0.5)) {
        vec3 _e1978 = Glow;
        vec3 _e1979 = color;
        float _e1981 = colmx;
        Glow = mix(_e1978, (_e1979 * 0.25), vec3(_e1981));
    } else {
        float _e1985 = Glow[0u];
        float _e1987 = Glow[1u];
        float _e1990 = Glow[2u];
        maxb = max(max(_e1985, _e1987), _e1990);
        vec3 _e1992 = orig1_;
        vec3 _e1993 = Ref;
        param_153 = (_e1992 + (_e1993 * 0.001));
        param_154 = 1.0;
        vec3 _e1996 = plant_u0028_vf3_u003b_f1_u003b(param_153, param_154);
        orig2_ = _e1996;
        vec3 _e1997 = Glow;
        param_155 = _e1997;
        param_156 = 1.0;
        vec3 _e1998 = plant_u0028_vf3_u003b_f1_u003b(param_155, param_156);
        Bloom = _e1998;
        vec3 _e1999 = orig2_;
        vec3 _e2000 = Bloom;
        Ref = abs((_e1999 - _e2000));
        float _e2004 = orig2_[1u];
        float _e2006 = orig2_[1u];
        float _e2009 = orig2_[2u];
        float _e2012 = orig2_[1u];
        float _e2014 = orig2_[1u];
        float _e2017 = orig2_[2u];
        mx0_ = (max(max(_e2004, _e2006), _e2009) - min(min(_e2012, _e2014), _e2017));
        float _e2021 = Bloom[1u];
        float _e2023 = Bloom[1u];
        float _e2026 = Bloom[2u];
        float _e2029 = Bloom[1u];
        float _e2031 = Bloom[1u];
        float _e2034 = Bloom[2u];
        mx2_ = (max(max(_e2021, _e2023), _e2026) - min(min(_e2029, _e2031), _e2034));
        float _e2037 = maxb;
        vec3 _e2038 = Bloom;
        vec3 _e2039 = orig2_;
        float _e2042 = w;
        vec3 _e2043 = Glow;
        float _e2045 = Ref[1u];
        float _e2047 = Ref[1u];
        float _e2050 = Ref[2u];
        vec3 _e2052 = Glow;
        float _e2054 = mx_1;
        float _e2055 = mx0_;
        vec3 _e2059 = color;
        vec3 _e2060 = Glow;
        float _e2061 = mx2_;
        float _e2064 = mx0_;
        float _e2065 = mx2_;
        vec3 _e2067 = Ref;
        float _e2071 = mx0_;
        float _e2073 = mx2_;
        Bloom = mix((min(_e2038, _e2039) * _e2037), (mix(mix(_e2043, (_e2052 * max(max(_e2045, _e2047), _e2050)), vec3(max(_e2054, _e2055))), mix(_e2059, _e2060, vec3(_e2061)), (_e2067 * max(_e2064, _e2065))) * _e2042), vec3(min(sqrt(((1.1 - _e2071) * (0.1 + _e2073))), 1.0)));
        float _e2081 = _group_0_binding_0_fs.m_glow_low;
        vec3 _e2082 = Glow;
        float _e2085 = _group_0_binding_0_fs.m_glow_high;
        vec3 _e2086 = Bloom;
        float _e2088 = colmx;
        float _e2090 = _group_0_binding_0_fs.m_glow_dist;
        float _e2091 = gamma_in;
        Glow = mix((_e2082 * _e2081), (_e2086 * _e2085), vec3(pow(_e2088, (_e2090 / _e2091))));
    }
    float _e2097 = _group_0_binding_0_fs.m_glow;
    if ((_e2097 < 0.5)) {
        float _e2100 = _group_0_binding_0_fs.glow;
        if ((_e2100 >= 0.0)) {
            vec3 _e2102 = color;
            vec3 _e2103 = Glow;
            float _e2106 = _group_0_binding_0_fs.glow;
            color = (_e2102 + ((_e2103 * 0.5) * _e2106));
        } else {
            vec3 _e2109 = color;
            float _e2111 = _group_0_binding_0_fs.glow;
            vec3 _e2113 = cmask2_;
            vec3 _e2114 = cmask2_;
            vec3 _e2119 = Glow;
            color = (_e2109 + ((min((_e2113 * _e2114), vec3(1.0)) * abs(_e2111)) * _e2119));
        }
    } else {
        vec3 _e2122 = one_1;
        vec3 _e2123 = cmask1_;
        float _e2125 = _group_0_binding_0_fs.m_glow_mask;
        cmask1_ = clamp(mix(_e2122, _e2123, vec3(_e2125)), vec3(0.0), vec3(1.0));
        vec3 _e2131 = color;
        float _e2133 = _group_0_binding_0_fs.glow;
        vec3 _e2135 = cmask1_;
        vec3 _e2137 = Glow;
        color = (_e2131 + ((_e2135 * abs(_e2133)) * _e2137));
    }
    vec3 _e2140 = color;
    float _e2142 = _group_0_binding_0_fs.gamma_out;
    color = pow(_e2140, vec3((1.0 / _e2142)));
    float _e2147 = color[0u];
    float _e2149 = color[1u];
    float _e2152 = color[2u];
    rc_1 = ((0.6 * sqrt(max(max(_e2147, _e2149), _e2152))) + 0.4);
    float _e2158 = _group_0_binding_0_fs.GDV_NOISE_ON;
    if ((_e2158 > 0.5)) {
        float _e2162 = _group_0_binding_0_fs.FinalViewportSize[1u];
        if ((_e2162 > 2000.0)) {
            float _e2165 = _group_0_binding_0_fs.noiseresd;
            float _e2167 = _group_0_binding_0_fs.noiseresd4kmult;
            local_5 = (_e2165 * _e2167);
        } else {
            float _e2170 = _group_0_binding_0_fs.noiseresd;
            local_5 = _e2170;
        }
        float _e2171 = local_5;
        noise_res = _e2171;
        float _e2173 = _group_0_binding_0_fs.noiseresd4kmult;
        bool _e2174 = (_e2173 > 1.0);
        phi_4777_ = _e2174;
        if (_e2174) {
            float _e2177 = _group_0_binding_0_fs.FinalViewportSize[1u];
            phi_4777_ = (_e2177 > 4200.0);
        }
        bool _e2180 = phi_4777_;
        float _e2183 = noise_res;
        noise_res = (_e2183 * float((_e2180 ? 2 : 1)));
        vec4 _e2186 = _group_0_binding_0_fs.OutputSize;
        vec2 _e2188 = vTexCoord_2;
        float _e2190 = noise_res;
        vec2 _e2193 = floor(((_e2186.xy * _e2188) / vec2(_e2190)));
        uint _e2195 = _group_0_binding_0_fs.FrameCount;
        param_157 = vec3(_e2193.x, _e2193.y, float(_e2195));
        vec3 _e2200 = noise_u0028_vf3_u003b(param_157);
        noise0_ = _e2200;
        float _e2202 = _group_0_binding_0_fs.noisetype;
        if ((_e2202 < 0.5)) {
            vec3 _e2204 = color;
            vec3 _e2205 = noise0_;
            float _e2207 = _group_0_binding_0_fs.addnoised;
            float _e2210 = rc_1;
            color = mix(_e2204, _e2205, vec3(((0.25 * abs(_e2207)) * _e2210)));
        } else {
            vec3 _e2214 = color;
            float _e2216 = noise0_[0u];
            float _e2219 = _group_0_binding_0_fs.addnoised;
            color = min((_e2214 * mix(1.0, (1.5 * _e2216), (0.5 * abs(_e2219)))), vec3(1.0));
        }
    }
    float _e2227 = orig1_[0u];
    float _e2229 = orig1_[1u];
    float _e2232 = orig1_[2u];
    colmx = max(max(_e2227, _e2229), _e2232);
    vec3 _e2234 = color;
    float _e2236 = _group_0_binding_0_fs.bmask;
    vec3 _e2237 = cmask2_;
    float _e2238 = colmx;
    vec3 _e2241 = color;
    float _e2243 = colmx;
    color = (_e2234 + (mix(_e2237, (_e2241 * (0.125 * (1.0 - _e2238))), vec3(min((20.0 * _e2243), 1.0))) * _e2236));
    float _e2251 = _group_0_binding_0_fs.bardir;
    if ((_e2251 < 0.0)) {
        float _e2253 = TATE;
        local_6 = _e2253;
    } else {
        float _e2255 = _group_0_binding_0_fs.bardir;
        local_6 = _e2255;
    }
    float _e2256 = local_6;
    adjusted_bardir = _e2256;
    float _e2258 = pos_3[1u];
    float _e2260 = pos_3[0u];
    float _e2261 = adjusted_bardir;
    param_158 = mix(_e2258, _e2260, _e2261);
    float _e2263 = humbar_u0028_f1_u003b(param_158);
    vec3 _e2264 = color;
    color = (_e2264 * _e2263);
    vec3 _e2266 = color;
    param_159 = vec4(_e2266.x, _e2266.y, _e2266.z, 1.0);
    param_160 = 2.2;
    vec4 _e2271 = HSM_Linearize_u0028_vf4_u003b_f1_u003b(param_159, param_160);
    FragColor = _e2271;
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
