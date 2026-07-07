import { IsString, IsNotEmpty } from 'class-validator';

export class CreateTechnologyDto {
  @IsString()
  @IsNotEmpty()
  nom: string;

  @IsString()
  @IsNotEmpty()
  iconImage: string;
}

