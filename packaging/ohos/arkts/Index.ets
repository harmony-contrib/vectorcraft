import { DefaultXComponent } from '@ohos-rs/ability';

@Entry
@Component
struct Index {
  build() {
    Stack() {
      DefaultXComponent({ moduleName: 'vectorcraft_ohos' })
    }
    .width('100%')
    .height('100%')
  }
}
